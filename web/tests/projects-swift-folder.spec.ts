import { expect, test } from "@playwright/test";
import { lookUpMap, selectionOf, type PickedFile } from "../src/storage/swiftFolder.ts";

const picked = (path: string): PickedFile => ({ path, file: new File([path], path.split("/").pop()!) });

function lookUpIn(paths: string[], relativePath: string) {
  const files = paths.map(picked);
  const selection = selectionOf(files);
  const [swiftPackage] = selection.packages;
  return lookUpMap(files, selection, swiftPackage, relativePath);
}

test("大文字小文字だけが違うファイルが二つあれば、どちらも選ばず「一つに決められない」とし、完全に一致する名前があればそれを使う", ({ browserName }) => {
  test.skip(browserName !== "chromium", "ページを開かない確かめなので一度だけ流す");
  const projectFile = "root/proj/sample.omstr/project.json";
  expect(lookUpIn([projectFile, "root/proj/photo.jpg", "root/proj/PHOTO.jpg"], "Photo.jpg")).toEqual({ found: false, reason: "ambiguous" });
  const exact = lookUpIn([projectFile, "root/proj/photo.jpg", "root/proj/PHOTO.jpg"], "PHOTO.jpg");
  expect(exact.found && exact.path).toBe("root/proj/PHOTO.jpg");
  const unique = lookUpIn([projectFile, "root/proj/photo.jpg"], "Photo.JPG");
  expect(unique.found && unique.path).toBe("root/proj/photo.jpg");
  expect(lookUpIn([projectFile, "root/proj/other.jpg"], "photo.jpg")).toEqual({ found: false, reason: "notFound" });
});
