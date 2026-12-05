import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, test } from "@playwright/test";
import { repositoryRoot } from "./support/environment.ts";
import { PROJECT_FILE_MESSAGES, STORAGE_MESSAGES } from "../src/storage/messages.ts";
import { PROJECT_FILE_PROBLEM_KINDS, type ProjectFileProblem } from "../src/storage/projectFileProblem.ts";

const rustBoundary = readFileSync(resolve(repositoryRoot, "core/crates/omstr-wasm/src/project_file.rs"), "utf8");

test("Rust の誤りの全部の種類に、その種類だけの日本語の文がある", ({ browserName }) => {
  test.skip(browserName !== "chromium", "ページを開かない確かめなので一度だけ流す");
  const rustKinds = [...new Set([...rustBoundary.matchAll(/"((?:project|archive|archiveWrite|encode)\.[A-Za-z]+)"/g)].map((match) => match[1]))].sort();
  expect([...PROJECT_FILE_PROBLEM_KINDS].sort()).toEqual(rustKinds);
  expect(Object.keys(PROJECT_FILE_MESSAGES).sort()).toEqual(rustKinds);
  const problem = (kind: (typeof PROJECT_FILE_PROBLEM_KINDS)[number]): ProjectFileProblem => ({ kind, detail: "x", found: 2, supported: 1 });
  const texts = PROJECT_FILE_PROBLEM_KINDS.map((kind) => PROJECT_FILE_MESSAGES[kind](problem(kind)));
  expect(new Set(texts).size).toBe(texts.length);
  const storageTexts = Object.values(STORAGE_MESSAGES);
  expect(new Set(storageTexts).size).toBe(storageTexts.length);
  for (const text of [...texts, ...storageTexts]) expect(text).toMatch(/[ぁ-んァ-ン一-龯]/);
});
