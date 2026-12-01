import type { Page } from "@playwright/test";

const browserNetworkNoise = [/^Failed to load resource/, /net::ERR_/, /^Fetch API cannot load/];

export function collectPageProblems(page: Page): string[] {
  const problems: string[] = [];
  page.on("pageerror", (error) => problems.push(`pageerror: ${error.message}`));
  page.on("console", (message) => {
    if (message.type() !== "error") return;
    const text = message.text();
    if (browserNetworkNoise.some((pattern) => pattern.test(text))) return;
    problems.push(`console.error: ${text}`);
  });
  return problems;
}
