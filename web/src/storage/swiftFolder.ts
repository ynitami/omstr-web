export type PickedFile = { path: string; file: File };

export type SwiftPackage = {
  packagePath: string;
  packageName: string;
  projectFile: File;
  parentSegments: string[];
};

export type MapLookup = { found: true; file: File; path: string } | { found: false; reason: "absolute" | "outsideSelection" | "notFound" | "ambiguous" };

export type FolderSelection = {
  rootName: string;
  packages: SwiftPackage[];
  selectedPackageItself: boolean;
};

const PACKAGE_SUFFIX = ".omstr";
const PROJECT_FILE = "project.json";

const segmentsOf = (path: string) => path.split("/").filter((segment) => segment.length > 0);
const comparable = (path: string) => path.normalize("NFC");
const looselyComparable = (path: string) => comparable(path).toLowerCase();

export function selectionOf(files: readonly PickedFile[]): FolderSelection {
  const rootName = files.length > 0 ? segmentsOf(files[0].path)[0] ?? "" : "";
  const packages: SwiftPackage[] = [];
  for (const picked of files) {
    const segments = segmentsOf(picked.path);
    if (segments.length < 2 || segments[segments.length - 1] !== PROJECT_FILE) continue;
    const packageName = segments[segments.length - 2];
    if (!packageName.toLowerCase().endsWith(PACKAGE_SUFFIX)) continue;
    const packageSegments = segments.slice(0, -1);
    packages.push({
      packagePath: packageSegments.join("/"),
      packageName,
      projectFile: picked.file,
      parentSegments: packageSegments.slice(0, -1),
    });
  }
  packages.sort((a, b) => a.packagePath.localeCompare(b.packagePath));
  const selectedPackageItself = packages.some((found) => found.parentSegments.length === 0);
  return { rootName, packages, selectedPackageItself };
}

function isAbsolute(relativePath: string): boolean {
  return relativePath.startsWith("/") || relativePath.startsWith("~") || /^[A-Za-z]:[\\/]/.test(relativePath) || relativePath.startsWith("\\\\");
}

export function resolvedSegments(parentSegments: readonly string[], relativePath: string): string[] | null {
  const resolved = [...parentSegments];
  for (const segment of relativePath.split("/")) {
    if (segment === "" || segment === ".") continue;
    if (segment === "..") {
      if (resolved.length <= 1) return null;
      resolved.pop();
      continue;
    }
    resolved.push(segment);
  }
  return resolved.length >= 2 ? resolved : null;
}

export function lookUpMap(files: readonly PickedFile[], selection: FolderSelection, swiftPackage: SwiftPackage, relativePath: string): MapLookup {
  if (isAbsolute(relativePath)) return { found: false, reason: "absolute" };
  const segments = resolvedSegments(swiftPackage.parentSegments, relativePath);
  if (!segments || segments[0] !== selection.rootName) return { found: false, reason: "outsideSelection" };
  const wanted = segments.join("/");
  const exact = files.filter((picked) => comparable(picked.path) === comparable(wanted));
  if (exact.length === 1) return { found: true, file: exact[0].file, path: exact[0].path };
  const loose = files.filter((picked) => looselyComparable(picked.path) === looselyComparable(wanted));
  if (loose.length === 1) return { found: true, file: loose[0].file, path: loose[0].path };
  return { found: false, reason: loose.length > 1 ? "ambiguous" : "notFound" };
}

export function pickedFilesOf(list: FileList | readonly File[]): PickedFile[] {
  return Array.from(list, (file) => ({ path: file.webkitRelativePath || file.name, file }));
}
