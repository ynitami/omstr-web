import { profilesDir, removeProfileDir } from "./storageProbe.ts";

export default function removeProfiles(): void {
  removeProfileDir(profilesDir);
}
