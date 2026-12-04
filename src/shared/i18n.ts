import type { UiLang } from "./types";

// O idioma vem do Rust (idioma do sistema), o mesmo usado no menu da bandeja.
const PT_BR = {
  prefsTitle: "Preferências",
  appearance: "Aparência",
  font: "Fonte",
  fontSystem: "Sistema",
  fontRounded: "Arredondada",
  fontSerif: "Serifada",
  fontMono: "Mono",
  fontHandwritten: "Manuscrita",
  size: "Tamanho",
  sizeSmall: "Pequeno",
  sizeMedium: "Médio",
  sizeLarge: "Grande",
  sizeHuge: "Enorme",
  textColor: "Cor do texto",
  white: "Branco",
  yellow: "Amarelo",
  green: "Verde",
  blue: "Azul",
  graphite: "Grafite",
  otherColor: "Outra cor",
  background: "Fundo",
  noBackground: "Sem fundo",
  black: "Preto",
  nightBlue: "Azul-noite",
  opacity: "Opacidade",
  translation: "Tradução",
  translateLyrics: "Traduzir a letra",
  translateTo: "Traduzir para",
  langPtBr: "Português (Brasil)",
  langEnUs: "Inglês (EUA)",
  langEs: "Espanhol",
  show: "Mostrar",
  originalAndTranslation: "Original + tradução",
  onlyTranslation: "Só tradução",
  translationNote:
    "Com a tradução ligada, as linhas da letra passam pelo servidor do Verso e são traduzidas pelo Microsoft Translator.",
  quotaExceeded:
    "A cota grátis de tradução deste mês acabou. Mostrando só a letra original até o mês virar. " +
    "Quer mais traduções? Considere apoiar o projeto ",
  quotaSupportLink: "me pagando um cafezinho",
  resetDefaults: "Restaurar padrão",
  sample1: "Letra de exemplo",
  sample2: "Arraste para posicionar",
  sample3: "Cmd/Ctrl+Shift+L para concluir",
  confirmPosition: "Confirmar posição",
  undoPosition: "Reverter posição",
  offset: "offset",
};

export type MsgKey = keyof typeof PT_BR;

const EN: Record<MsgKey, string> = {
  prefsTitle: "Preferences",
  appearance: "Appearance",
  font: "Font",
  fontSystem: "System",
  fontRounded: "Rounded",
  fontSerif: "Serif",
  fontMono: "Mono",
  fontHandwritten: "Handwritten",
  size: "Size",
  sizeSmall: "Small",
  sizeMedium: "Medium",
  sizeLarge: "Large",
  sizeHuge: "Huge",
  textColor: "Text color",
  white: "White",
  yellow: "Yellow",
  green: "Green",
  blue: "Blue",
  graphite: "Graphite",
  otherColor: "Other color",
  background: "Background",
  noBackground: "No background",
  black: "Black",
  nightBlue: "Midnight blue",
  opacity: "Opacity",
  translation: "Translation",
  translateLyrics: "Translate the lyrics",
  translateTo: "Translate to",
  langPtBr: "Portuguese (Brazil)",
  langEnUs: "English (US)",
  langEs: "Spanish",
  show: "Show",
  originalAndTranslation: "Original + translation",
  onlyTranslation: "Translation only",
  translationNote:
    "With translation on, the lyric lines go through the Verso server and are translated by Microsoft Translator.",
  quotaExceeded:
    "This month's free translation quota has run out. Showing only the original lyrics until next month. " +
    "Want more translations? Consider supporting the project by ",
  quotaSupportLink: "buying me a coffee",
  resetDefaults: "Restore defaults",
  sample1: "Sample lyrics",
  sample2: "Drag to position",
  sample3: "Cmd/Ctrl+Shift+L to finish",
  confirmPosition: "Confirm position",
  undoPosition: "Undo position",
  offset: "offset",
};

const ES: Record<MsgKey, string> = {
  prefsTitle: "Preferencias",
  appearance: "Apariencia",
  font: "Fuente",
  fontSystem: "Sistema",
  fontRounded: "Redondeada",
  fontSerif: "Con serifa",
  fontMono: "Mono",
  fontHandwritten: "Manuscrita",
  size: "Tamaño",
  sizeSmall: "Pequeño",
  sizeMedium: "Mediano",
  sizeLarge: "Grande",
  sizeHuge: "Enorme",
  textColor: "Color del texto",
  white: "Blanco",
  yellow: "Amarillo",
  green: "Verde",
  blue: "Azul",
  graphite: "Grafito",
  otherColor: "Otro color",
  background: "Fondo",
  noBackground: "Sin fondo",
  black: "Negro",
  nightBlue: "Azul noche",
  opacity: "Opacidad",
  translation: "Traducción",
  translateLyrics: "Traducir la letra",
  translateTo: "Traducir a",
  langPtBr: "Portugués (Brasil)",
  langEnUs: "Inglés (EE. UU.)",
  langEs: "Español",
  show: "Mostrar",
  originalAndTranslation: "Original + traducción",
  onlyTranslation: "Solo traducción",
  translationNote:
    "Con la traducción activada, las líneas de la letra pasan por el servidor de Verso y las traduce Microsoft Translator.",
  quotaExceeded:
    "Se agotó la cuota gratuita de traducción de este mes. Se muestra solo la letra original hasta que cambie el mes. " +
    "¿Quieres más traducciones? Considera apoyar el proyecto ",
  quotaSupportLink: "invitándome un café",
  resetDefaults: "Restablecer valores",
  sample1: "Letra de ejemplo",
  sample2: "Arrastra para colocarla",
  sample3: "Cmd/Ctrl+Shift+L para terminar",
  confirmPosition: "Confirmar posición",
  undoPosition: "Deshacer posición",
  offset: "ajuste",
};

const DICTS: Record<UiLang, Record<MsgKey, string>> = { "pt-BR": PT_BR, en: EN, es: ES };

let current: UiLang = "pt-BR";

export function setLang(lang: UiLang) {
  current = lang in DICTS ? lang : "en";
  document.documentElement.lang = current;
}

export function t(key: MsgKey): string {
  return DICTS[current][key];
}

/** Aplica os textos marcados com `data-i18n` (conteúdo) e `data-i18n-title` (atributo title). */
export function localize(root: ParentNode = document) {
  root.querySelectorAll<HTMLElement>("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n as MsgKey);
  });
  root.querySelectorAll<HTMLElement>("[data-i18n-title]").forEach((el) => {
    el.title = t(el.dataset.i18nTitle as MsgKey);
  });
}
