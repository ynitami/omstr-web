import type { ProjectFileProblem, ProjectFileProblemKind } from "./projectFileProblem";
import type { StorageProblemKind } from "./storageProblem";

const versionText = (value: number | null) => (value === null ? "不明" : String(value));

export const PROJECT_FILE_MESSAGES = {
  "project.unreadableJson": () => "project.json が JSON として読めません。ファイルが壊れているか、omstr のプロジェクトではありません。",
  "project.notAProject": () => "project.json が omstr のプロジェクトの形をしていません。",
  "project.missingVersion": () => "project.json に保存形式の版（formatVersion）が書いてありません。",
  "project.newerVersion": (problem) =>
    `このプロジェクトは新しい版の omstr で保存されています（版 ${versionText(problem.found)}）。このアプリが読めるのは版 ${versionText(problem.supported)} までです。アプリを新しくしてから取り込んでください。`,
  "project.missingMigration": (problem) =>
    `版 ${versionText(problem.found)} の古いプロジェクトは読めません。Swift 版の omstr で一度開いて保存し直してから取り込んでください。`,
  "project.unconvertibleDescription": (problem) =>
    `コントロール ${problem.detail} の定義を今の形に直せないので、プロジェクトを読めません。`,
  "project.undecodableEvent": () =>
    "project.json の中身に omstr が書かない形が含まれているので読めません。手で書き換えたか、別の道具で書いたファイルかもしれません。",
  "project.unknownFork": (problem) => `分岐 ${problem.detail} が定義されていないのに、コースから使われています。`,
  "project.forkContainsItself": (problem) => `分岐 ${problem.detail} が自分自身を含んでいるので読めません。`,
  "project.forkStillReferenced": (problem) => `分岐 ${problem.detail} がまだほかから使われています。`,
  "project.forksNestedTooDeeply": (problem) =>
    `分岐の入れ子が深すぎます（${versionText(problem.found)} 段）。このアプリが読めるのは ${versionText(problem.supported)} 段までです。`,
  "archive.notAZip": () => "zip のファイルではありません。.omz（以前の .omstrz も可）か、それを固め直した .zip を選んでください。",
  "archive.truncated": () => "ファイルが途中までしかありません。ダウンロードやコピーが終わってから取り込み直してください。",
  "archive.corrupt": () => "zip の中身が壊れていて解けません。書き出し直したファイルで取り込み直してください。",
  "archive.unsupported": (problem) => `この zip は読めない形で固めてあります（${problem.detail}）。omstr で書き出したファイルを選んでください。`,
  "archive.unsafeName": (problem) => `zip の中に、取り込めない名前のファイルがあります（${problem.detail}）。`,
  "archive.duplicateName": (problem) => `zip の中に同じ名前のファイルが二つあります（${problem.detail}）。`,
  "archive.crcMismatch": (problem) => `zip の中のファイルが壊れています（${problem.detail}）。書き出し直したファイルで取り込み直してください。`,
  "archive.tooLarge": (problem) => `zip の中のファイルが大きすぎます（${problem.detail}。1 ファイル 1 GiB まで）。`,
  "archive.missingManifest": () => "zip の中に目録（manifest.json）がありません。omstr で書き出したファイルを選んでください。",
  "archive.unreadableManifest": () => "zip の中の目録（manifest.json）が読めません。",
  "archive.newerArchiveVersion": (problem) =>
    `このファイルは新しい版の omstr で書き出されています（zip の版 ${versionText(problem.found)}）。このアプリが読めるのは版 ${versionText(problem.supported)} までです。アプリを新しくしてから取り込んでください。`,
  "archive.missingEntry": (problem) => `目録に書いてあるファイルが zip の中にありません（${problem.detail}）。`,
  "archive.invalidArchiveVersion": (problem) => `zip の目録の版（${versionText(problem.found)}）が正しくありません。`,
  "archive.repeatedEntry": (problem) => `zip の目録が同じファイルを二度指しています（${problem.detail}）。`,
  "archive.tooLargeInTotal": () => "zip の中の地図が合わせて大きすぎます（合わせて 1 GiB まで）。",
  "archive.unknownUnderlay": (problem) => `zip の目録に、プロジェクトに無い下絵（${problem.detail}）の地図があります。`,
  "encode.nonFiniteNumber": () => "プロジェクトに書けない値（数でない値か無限大）が含まれているので保存できません。",
  "archiveWrite.unknownUnderlay": (problem) => `プロジェクトに無い下絵（${problem.detail}）の地図は書き出せません。`,
  "archiveWrite.unsafeUnderlayID": (problem) => `下絵の名前（${problem.detail}）が zip の中の名前に使えないので書き出せません。`,
  "archiveWrite.tooLarge": () => "書き出す zip が大きすぎます（4 GiB まで）。",
} satisfies Record<ProjectFileProblemKind, (problem: ProjectFileProblem) => string>;

export function projectFileMessage(problem: ProjectFileProblem): string {
  return PROJECT_FILE_MESSAGES[problem.kind](problem);
}

export const STORAGE_MESSAGES = {
  deviceStorageUnavailable:
    "このブラウザでは端末内に保存できません（Safari のプライベートブラウズなど）。取り込んだプロジェクトはこのページを閉じると消えるので、書き出して残してください。",
  quotaExceeded: "端末の空き容量が足りないので保存できませんでした。ほかのプロジェクトを書き出してから消すか、空き容量を増やしてください。",
  permissionDenied: "ブラウザが端末内への保存を許していないので保存できませんでした。",
  openInAnotherTab: "このプロジェクトは別のタブで開いています。そのタブを閉じるまで、ここでは読むだけです。",
  newerLayout:
    "端末内のデータは、新しい版のアプリが書いたものです。このページは古い版なので読み書きしません。ページを開き直すか、アプリを新しくしてください。",
  layoutChangedByNewerTab: "別のタブの新しい版のアプリが端末内のデータを移し替えました。ページを開き直してください。",
  waitingForOtherTabs: "ほかのタブが端末内のデータを使っています。古い版のアプリを開いているタブがあれば閉じてください。",
  projectMissing: "このプロジェクトは端末内にありません（別のタブで消されたかもしれません）。",
  runMissing: "この走りは端末内にありません。",
  writeFailed: "端末内に書けませんでした。",
  saveFileChangedElsewhere:
    "上書きする先のファイルが、ほかで変えられています。書き潰さないように保存をやめました。別の名前で保存するか、書き出してください。",
  saveFilePermissionDenied: "ファイルへの書き込みが許されなかったので、上書き保存をやめました。書き出し（ダウンロード）で保存してください。",
  saveFileUnavailable: "このブラウザは元のファイルへの上書き保存ができません。書き出し（ダウンロード）で保存してください。",
} satisfies Record<StorageProblemKind, string>;

export const PERSIST_DENIED_MESSAGE =
  "このブラウザは端末内のデータを守る設定（永続化）を許していません。空き容量が足りなくなると、ブラウザが端末内のデータを消すことがあります。Safari では、7 日間このサイトを使わないと消えることがあります。大事なプロジェクトは書き出して残してください。";

export const PERSIST_GRANTED_MESSAGE = "このブラウザは端末内のデータを守る設定（永続化）を許しています。";

export function mapScaleChangeMessage(change: { from: number; to: number } | null): string {
  return change ? `地図の縮尺を、基準の OCAD の下絵の縮尺に合わせて 1:${change.from} から 1:${change.to} にしました。` : "";
}
