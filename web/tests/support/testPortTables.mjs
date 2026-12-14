export const cells = (line) => line.trim().replace(/^\|/, "").replace(/\|$/, "").split("|").map((cell) => cell.trim());
export const isSeparator = (line) => /^\|\s*:?-{3,}/.test(line ?? "");

export function sections(markdown) {
  const found = {};
  let current = null;
  for (const line of markdown.split("\n")) {
    const heading = line.match(/^## (.+)$/);
    if (heading) {
      current = heading[1].trim();
      found[current] = [];
    } else if (current) {
      found[current].push(line);
    }
  }
  return found;
}

export function rowsOf(lines) {
  const rows = lines.filter((line) => line.startsWith("|"));
  if (rows.length < 2) return [];
  const header = cells(rows[0]);
  return rows.slice(2).map((line) => Object.fromEntries(cells(line).map((cell, index) => [header[index], cell])));
}

export function headerAbove(lines, index) {
  for (let at = index; at > 0; at -= 1) {
    if (isSeparator(lines[at])) return cells(lines[at - 1]);
    if (!lines[at].startsWith("|")) return null;
  }
  return null;
}

export const snake = (method) =>
  method
    .replace(/^test/, "")
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/([A-Z])([A-Z][a-z])/g, "$1_$2")
    .toLowerCase();

export const mentions = (text, method) => text.includes(method) || text.includes(snake(method));

export const count = (list) => list.reduce((counts, key) => counts.set(key, (counts.get(key) ?? 0) + 1), new Map());

export function resultsOf(report) {
  const found = [];
  const walk = (suite, file) => {
    const here = suite.file ?? file;
    for (const child of suite.suites ?? []) walk(child, here);
    for (const spec of suite.specs ?? []) {
      for (const test of spec.tests ?? []) {
        for (const result of test.results ?? []) found.push({ file: spec.file ?? here, title: spec.title, project: test.projectName, status: result.status });
      }
    }
  };
  for (const suite of report.suites ?? []) walk(suite, suite.file);
  return found;
}
