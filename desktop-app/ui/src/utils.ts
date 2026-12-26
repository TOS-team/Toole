// je formate une taille en octets avec des unités décimales (×1000), comme
// le font les systèmes de fichiers : 1000 octets = 1 Ko. J'écris la virgule
// française et je ne garde une décimale que sous 10, où elle est utile
export function formatSize(bytes: number): string {
  const units = ["o", "Ko", "Mo", "Go", "To"];
  let value = bytes;
  let i = 0;
  while (value >= 1000 && i < units.length - 1) {
    value /= 1000;
    i++;
  }
  // un arrondi ne doit jamais afficher « 1000 Ko » au lieu de « 1 Mo »
  if (i > 0 && Math.round(value) >= 1000 && i < units.length - 1) {
    value /= 1000;
    i++;
  }
  const text = i > 0 && value < 9.95 ? value.toFixed(1).replace(/\.0$/, "") : String(Math.round(value));
  return `${text.replace(".", ",")} ${units[i]}`;
}

// j'accorde un nom avec son nombre : « 1 élément », « 3 éléments »
export function plural(n: number, word: string): string {
  return `${n} ${word}${n > 1 ? "s" : ""}`;
}

// je tire le nom de fichier d'un chemin, peu importe le séparateur (Windows
// utilise « \ » : split sur "/" seul rendrait le chemin complet en nom)
export function basename(p: string): string {
  return p.split(/[\\/]/).pop() || p;
}

// j'arrondis le temps restant : au-delà d'une minute, les secondes ne
// feraient que clignoter
export function formatRemaining(seconds: number): string {
  if (seconds < 1) return "presque fini";
  if (seconds < 60) return `${Math.ceil(seconds)} s restantes`;
  if (seconds < 3600) return `${Math.ceil(seconds / 60)} min restantes`;
  return `${Math.ceil(seconds / 3600)} h restantes`;
}

// je résume un lot par son premier nom : « rapport.pdf et 2 autres »
export function batchTitle(files: string[] | undefined, id: string): string {
  if (!files?.length) return `Transfert ${id.slice(0, 8)}`;
  const first = basename(files[0]);
  return files.length > 1 ? `${first} et ${plural(files.length - 1, "autre")}` : first;
}

// je liste les extensions que je sais reconnaître pour choisir une icône
const IMAGE_EXT = new Set(["png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "svg", "avif"]);
const DOC_EXT = new Set(["pdf", "txt", "md", "doc", "docx", "odt", "html", "htm", "csv", "xls", "xlsx", "ppt", "pptx"]);
const ARCHIVE_EXT = new Set(["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "zst"]);
const VIDEO_EXT = new Set(["mp4", "mkv", "webm", "avi", "mov", "m4v", "wmv", "flv"]);
const AUDIO_EXT = new Set(["mp3", "wav", "flac", "ogg", "m4a", "aac", "opus"]);
const CODE_EXT = new Set(["rs", "js", "ts", "jsx", "tsx", "py", "java", "c", "cpp", "h", "hpp", "go", "rb", "php", "sh", "json", "toml", "yaml", "yml", "xml", "sql", "css", "scss", "vue", "html"]);

// je renvoie l'extension d'un nom de fichier (sans le point, en minuscules),
// ou une chaîne vide si le nom n'en a pas
export function extOf(name: string): string {
  const i = name.lastIndexOf(".");
  if (i <= 0) return "";
  return name.slice(i + 1).toLowerCase();
}

// je décris visuellement un fichier : icône à afficher et miniature ou non
export interface FileVisual {
  icon: string;
  thumb: boolean;
}

// icone ou miniature associee a un fichier selon son type
export function fileVisual(name: string): FileVisual {
  const ext = extOf(name);
  if (IMAGE_EXT.has(ext)) return { icon: "image", thumb: true };
  if (VIDEO_EXT.has(ext)) return { icon: "movie", thumb: false };
  if (AUDIO_EXT.has(ext)) return { icon: "music", thumb: false };
  if (ARCHIVE_EXT.has(ext)) return { icon: "folder-zip", thumb: false };
  if (CODE_EXT.has(ext)) return { icon: "code", thumb: false };
  if (DOC_EXT.has(ext)) return { icon: "document", thumb: false };
  return { icon: "file", thumb: false };
}
