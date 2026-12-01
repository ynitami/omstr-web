import { execFileSync } from "node:child_process";

export const UNVERSIONED_BUILD_MARK = "開発版";

export function resolveBuildMark(env: NodeJS.ProcessEnv, cwd: string): string {
  const pagesCommit = env.CF_PAGES_COMMIT_SHA?.trim();
  if (pagesCommit) return pagesCommit.slice(0, 7);
  try {
    const sha = execFileSync("git", ["rev-parse", "--short=7", "HEAD"], {
      cwd,
      env,
      stdio: ["ignore", "pipe", "ignore"],
    })
      .toString()
      .trim();
    return sha || UNVERSIONED_BUILD_MARK;
  } catch {
    return UNVERSIONED_BUILD_MARK;
  }
}
