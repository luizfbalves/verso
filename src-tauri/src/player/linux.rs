//! Linux: lê o que está tocando pelo MPRIS (D-Bus de sessão), que o Spotify e os navegadores
//! (YouTube Music) publicam como `org.mpris.MediaPlayer2.<player>`.

use super::{pick_smtc, NowPlaying, Player, PlayerError, SmtcSource};
use std::collections::HashMap;
use std::sync::Mutex;
use zbus::blocking::fdo::{DBusProxy, PropertiesProxy};
use zbus::blocking::Connection;
use zbus::names::InterfaceName;
use zbus::zvariant::{OwnedValue, Value};

const BUS_PREFIX: &str = "org.mpris.MediaPlayer2.";
const OBJECT_PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER_IFACE: &str = "org.mpris.MediaPlayer2.Player";

/// Mantém a conexão com o barramento entre as consultas (uma por segundo); se ela cair, a
/// próxima consulta reconecta.
#[derive(Default)]
pub struct MprisPlayer {
    conn: Mutex<Option<Connection>>,
}

fn err(e: zbus::Error) -> PlayerError {
    PlayerError(format!("MPRIS: {e}"))
}

fn fdo_err(e: zbus::fdo::Error) -> PlayerError {
    PlayerError(format!("MPRIS: {e}"))
}

impl MprisPlayer {
    fn connection(&self) -> Result<Connection, PlayerError> {
        let mut guard = self.conn.lock().unwrap();
        if let Some(c) = guard.as_ref() {
            return Ok(c.clone());
        }
        let c = Connection::session().map_err(err)?;
        *guard = Some(c.clone());
        Ok(c)
    }

    fn players(&self, conn: &Connection) -> Result<Vec<String>, PlayerError> {
        let names = DBusProxy::new(conn).map_err(err)?.list_names().map_err(fdo_err)?;
        Ok(names.into_iter().map(|n| n.to_string()).filter(|n| n.starts_with(BUS_PREFIX)).collect())
    }
}

fn read_player(conn: &Connection, bus_name: &str) -> Result<Option<NowPlaying>, PlayerError> {
    let props = PropertiesProxy::builder(conn)
        .destination(bus_name)
        .map_err(err)?
        .path(OBJECT_PATH)
        .map_err(err)?
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .map_err(err)?;
    let iface = InterfaceName::from_static_str_unchecked(PLAYER_IFACE);
    let all = props.get_all(iface).map_err(fdo_err)?;
    Ok(parse_properties(&all))
}

impl Player for MprisPlayer {
    fn now_playing(&self) -> Result<Option<NowPlaying>, PlayerError> {
        let conn = self.connection()?;
        let names = match self.players(&conn) {
            Ok(n) => n,
            Err(e) => {
                *self.conn.lock().unwrap() = None;
                return Err(e);
            }
        };
        let mut candidates = Vec::new();
        for name in names {
            let Some(src) = mpris_source(&name[BUS_PREFIX.len()..]) else { continue };
            // Um player com erro (ex.: navegador fechando) não pode derrubar a leitura dos outros.
            match read_player(&conn, &name) {
                Ok(Some(np)) => candidates.push((src, np)),
                Ok(None) => {}
                Err(e) => eprintln!("player ({name}): {e}"),
            }
        }
        Ok(pick_smtc(candidates))
    }
}

/// Classifica um player MPRIS pelo nome no barramento (sem o prefixo), com as mesmas fontes do
/// Windows: o Spotify e navegadores, por causa do YouTube Music. Navegadores registram um nome
/// por instância (`chromium.instance1234`, `firefox.instance_1_42`).
pub fn mpris_source(player: &str) -> Option<SmtcSource> {
    const BROWSERS: [&str; 7] = ["chromium", "chrome", "firefox", "brave", "vivaldi", "opera", "msedge"];
    let id = player.to_lowercase();
    if id.contains("spotify") {
        Some(SmtcSource::Spotify)
    } else if BROWSERS.iter().any(|b| id.starts_with(b)) || id == "plasma-browser-integration" {
        Some(SmtcSource::Browser)
    } else {
        None
    }
}

fn as_i64(v: &Value) -> Option<i64> {
    match v {
        Value::I64(n) => Some(*n),
        // O Spotify já mandou `mpris:length` como inteiro sem sinal, fora da especificação.
        Value::U64(n) => i64::try_from(*n).ok(),
        Value::I32(n) => Some(i64::from(*n)),
        Value::U32(n) => Some(i64::from(*n)),
        Value::F64(n) => Some(*n as i64),
        Value::Value(inner) => as_i64(inner),
        _ => None,
    }
}

fn as_string(v: &Value) -> Option<String> {
    match v {
        Value::Str(s) => Some(s.to_string()),
        Value::Value(inner) => as_string(inner),
        _ => None,
    }
}

/// `xesam:artist` é uma lista pela especificação, mas há players que mandam uma string.
fn artists(v: &Value) -> Option<String> {
    match v {
        Value::Array(a) => {
            let names: Vec<String> = a.iter().filter_map(as_string).filter(|s| !s.is_empty()).collect();
            Some(names.join(", "))
        }
        Value::Value(inner) => artists(inner),
        other => as_string(other),
    }
}

fn us_to_ms(us: i64) -> u64 {
    (us.max(0) / 1000) as u64
}

/// Monta o `NowPlaying` a partir das propriedades de `org.mpris.MediaPlayer2.Player`. `None`
/// quando o player está parado ou sem faixa.
pub fn parse_properties(props: &HashMap<String, OwnedValue>) -> Option<NowPlaying> {
    let status = props.get("PlaybackStatus").and_then(|v| as_string(v))?;
    if status == "Stopped" {
        return None;
    }
    let meta: HashMap<String, OwnedValue> = props.get("Metadata").and_then(|v| v.try_clone().ok()?.try_into().ok())?;
    let get = |k: &str| meta.get(k).map(|v| &**v);
    let title = get("xesam:title").and_then(as_string).unwrap_or_default();
    if title.trim().is_empty() {
        return None;
    }
    let duration_ms = get("mpris:length").and_then(as_i64).map_or(0, us_to_ms);
    let mut position_ms = props.get("Position").and_then(|v| as_i64(v)).map_or(0, us_to_ms);
    if duration_ms > 0 {
        position_ms = position_ms.min(duration_ms);
    }
    Some(NowPlaying {
        title,
        artist: get("xesam:artist").and_then(artists).unwrap_or_default(),
        album: get("xesam:album").and_then(as_string).unwrap_or_default(),
        duration_ms,
        position_ms,
        is_playing: status == "Playing",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::Array;

    fn owned<'a>(v: impl Into<Value<'a>>) -> OwnedValue {
        OwnedValue::try_from(v.into()).unwrap()
    }

    fn props(status: &str, meta: Vec<(&str, OwnedValue)>, position_us: i64) -> HashMap<String, OwnedValue> {
        let meta: HashMap<String, OwnedValue> = meta.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        HashMap::from([
            ("PlaybackStatus".to_string(), owned(status)),
            ("Metadata".to_string(), owned(meta)),
            ("Position".to_string(), owned(position_us)),
        ])
    }

    fn spotify_meta(length: OwnedValue) -> Vec<(&'static str, OwnedValue)> {
        vec![
            ("xesam:title", owned("Canção Teste")),
            ("xesam:artist", owned(Array::from(vec!["Banda Fictícia", "Convidada"]))),
            ("xesam:album", owned("Álbum")),
            ("mpris:length", length),
        ]
    }

    #[test]
    fn le_faixa_tocando() {
        let np = parse_properties(&props("Playing", spotify_meta(owned(180_500_000i64)), 42_250_000)).unwrap();
        assert_eq!(np.title, "Canção Teste");
        assert_eq!(np.artist, "Banda Fictícia, Convidada");
        assert_eq!(np.album, "Álbum");
        assert_eq!(np.duration_ms, 180_500);
        assert_eq!(np.position_ms, 42_250);
        assert!(np.is_playing);
    }

    #[test]
    fn aceita_duracao_sem_sinal_e_artista_string() {
        let mut meta = spotify_meta(owned(200_000_000u64));
        meta[1] = ("xesam:artist", owned("Solo"));
        let np = parse_properties(&props("Paused", meta, 0)).unwrap();
        assert_eq!(np.duration_ms, 200_000);
        assert_eq!(np.artist, "Solo");
        assert!(!np.is_playing);
    }

    #[test]
    fn posicao_nunca_passa_da_duracao_nem_fica_negativa() {
        let np = parse_properties(&props("Playing", spotify_meta(owned(10_000_000i64)), 99_000_000)).unwrap();
        assert_eq!(np.position_ms, 10_000);
        let np = parse_properties(&props("Playing", spotify_meta(owned(10_000_000i64)), -5)).unwrap();
        assert_eq!(np.position_ms, 0);
    }

    #[test]
    fn parado_ou_sem_faixa_e_none() {
        assert_eq!(parse_properties(&props("Stopped", spotify_meta(owned(1i64)), 0)), None);
        assert_eq!(parse_properties(&props("Playing", vec![], 0)), None);
        assert_eq!(parse_properties(&HashMap::new()), None);
    }

    #[test]
    fn mpris_source_por_nome() {
        assert_eq!(mpris_source("spotify"), Some(SmtcSource::Spotify));
        assert_eq!(mpris_source("chromium.instance12345"), Some(SmtcSource::Browser));
        assert_eq!(mpris_source("firefox.instance_1_42"), Some(SmtcSource::Browser));
        assert_eq!(mpris_source("brave.instance777"), Some(SmtcSource::Browser));
        assert_eq!(mpris_source("plasma-browser-integration"), Some(SmtcSource::Browser));
        assert_eq!(mpris_source("vlc"), None);
        assert_eq!(mpris_source("rhythmbox"), None);
    }
}
