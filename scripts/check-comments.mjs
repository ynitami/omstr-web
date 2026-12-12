import { readdirSync, readFileSync } from "node:fs";
import { dirname, extname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

const scanned = [
  { directory: "core/crates", extensions: [".rs"] },
  { directory: "web/src", extensions: [".ts"], skip: ["pkg"] },
  { directory: "web/tests", extensions: [".ts"] },
  { directory: "web/build", extensions: [".ts"] },
  { directory: "scripts", extensions: [".mjs"] },
];

const allowedFiles = {
  "core/crates/omstr-model/src/number_placement.rs": "Purple Pen から移した出どころの表示",
  "core/crates/omstr-ocad/src/file.rs": "Purple Pen から移した出どころの表示",
  "core/crates/omstr-ocad/src/structures.rs": "Purple Pen から移した出どころの表示",
  "core/crates/omstr-ocad/src/writer.rs": "Purple Pen から移した出どころの表示",
  "core/crates/omstr-symbolize/src/line_layout.rs": "Purple Pen から移した出どころの表示",
  "core/crates/omstr-symbolize/src/purple_insertion.rs": "Purple Pen から移した出どころの表示",
  "core/crates/omstr-symbolize/src/symbolizer.rs": "Purple Pen から移した出どころの表示",
};

const allowedDirectories = {
  "core/crates/omstr-track": "試作の crate。本番の段に入れるときに、説明を名前と型とテストへ移す",
};

function files(directory, extensions, skip = []) {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return skip.includes(entry.name) || entry.name === "target" ? [] : files(path, extensions, skip);
    return extensions.includes(extname(entry.name)) && !entry.name.endsWith(".d.ts") ? [path] : [];
  });
}

const regexCanFollow = new Set(["", "(", ",", "=", ":", "[", "!", "&", "|", "?", "{", "}", ";", "+", "-", "*", "%", "<", ">", "~", "^"]);

function skipQuoted(text, start, quote) {
  let index = start + 1;
  while (index < text.length && text[index] !== quote) index += text[index] === "\\" ? 2 : 1;
  return index + 1;
}

function skipRegex(text, start) {
  let index = start + 1;
  let inClass = false;
  while (index < text.length && text[index] !== "\n") {
    const char = text[index];
    if (char === "\\") index += 1;
    else if (char === "[") inClass = true;
    else if (char === "]") inClass = false;
    else if (char === "/" && !inClass) return index + 1;
    index += 1;
  }
  return index;
}

function skipRustString(text, start) {
  const raw = /^(?:b?r)(#*)"/.exec(text.slice(start, start + 260));
  if (raw) {
    const end = text.indexOf(`"${raw[1]}`, start + raw[0].length);
    return end < 0 ? text.length : end + 1 + raw[1].length;
  }
  return null;
}

function commentLines(text, language) {
  const lines = [];
  const lineAt = (index) => text.slice(0, index).split("\n").length;
  const templates = [];
  let previous = "";
  let index = 0;
  while (index < text.length) {
    const char = text[index];
    const next = text[index + 1];
    if (/\s/.test(char)) {
      index += 1;
      continue;
    }
    if (char === "/" && (next === "/" || next === "*")) {
      lines.push(lineAt(index));
      if (next === "/") {
        const end = text.indexOf("\n", index);
        index = end < 0 ? text.length : end;
      } else {
        let depth = 0;
        let cursor = index;
        do {
          if (text.startsWith("/*", cursor)) {
            depth += 1;
            cursor += 2;
          } else if (text.startsWith("*/", cursor)) {
            depth -= language === "rust" ? 1 : depth;
            cursor += 2;
          } else cursor += 1;
        } while (depth > 0 && cursor < text.length);
        index = cursor;
      }
      continue;
    }
    if (language === "rust") {
      if ((char === "r" || char === "b") && !/[A-Za-z0-9_]/.test(text[index - 1] ?? "")) {
        const end = skipRustString(text, index);
        if (end !== null) {
          index = end;
          previous = '"';
          continue;
        }
      }
      if (char === '"') {
        index = skipQuoted(text, index, '"');
        previous = '"';
        continue;
      }
      if (char === "'") {
        const literal = /^'(?:\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^\\'\n])'/u.exec(text.slice(index, index + 16));
        index += literal ? literal[0].length : 1;
        previous = "'";
        continue;
      }
    } else {
      if (char === '"' || char === "'") {
        index = skipQuoted(text, index, char);
        previous = char;
        continue;
      }
      if (char === "`" || (char === "}" && templates.at(-1) === 0)) {
        if (char === "}") templates.pop();
        let cursor = index + 1;
        while (cursor < text.length && text[cursor] !== "`" && !text.startsWith("${", cursor)) cursor += text[cursor] === "\\" ? 2 : 1;
        if (text.startsWith("${", cursor)) {
          templates.push(0);
          index = cursor + 2;
          previous = "{";
        } else {
          index = cursor + 1;
          previous = "`";
        }
        continue;
      }
      if (char === "{" && templates.length > 0) templates[templates.length - 1] += 1;
      if (char === "}" && templates.length > 0) templates[templates.length - 1] -= 1;
      if (char === "/" && (regexCanFollow.has(previous) || /\b(?:return|typeof|case|of|in)$/.test(text.slice(Math.max(0, index - 8), index).trimEnd()))) {
        index = skipRegex(text, index);
        previous = "/";
        continue;
      }
    }
    previous = /[A-Za-z0-9_$]/.test(char) ? "a" : char;
    index += 1;
  }
  return lines;
}

const problems = [];
const filesWithComments = new Set();
for (const { directory, extensions, skip } of scanned) {
  for (const path of files(join(root, directory), extensions, skip)) {
    const name = relative(root, path);
    const lines = commentLines(readFileSync(path, "utf8"), extname(path) === ".rs" ? "rust" : "script");
    if (lines.length === 0) continue;
    filesWithComments.add(name);
    const allowed = name in allowedFiles || Object.keys(allowedDirectories).some((prefix) => name.startsWith(`${prefix}/`));
    if (!allowed) problems.push(...lines.map((line) => `${name}:${line}: コメントを書かず、名前・型・テストで表す`));
  }
}
for (const name of Object.keys(allowedFiles)) {
  if (!filesWithComments.has(name)) problems.push(`${name} にもうコメントが無いので、scripts/check-comments.mjs の allowedFiles から消す`);
}
for (const prefix of Object.keys(allowedDirectories)) {
  if (![...filesWithComments].some((name) => name.startsWith(`${prefix}/`))) {
    problems.push(`${prefix} にもうコメントが無いので、scripts/check-comments.mjs の allowedDirectories から消す`);
  }
}

if (problems.length > 0) {
  for (const problem of problems) console.error(problem);
  process.exit(1);
}
