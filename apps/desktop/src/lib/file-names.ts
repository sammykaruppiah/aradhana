/**
 * A media file name from the engine must be a single name in the media
 * folder: no folders, no `..`, no drive. Every media file is named by
 * Aradhana itself (`<id>.<ext>`), so anything else came from a damaged or
 * crafted schedule or remote command, and is not shown.
 */
export function isPlainFileName(name: string): boolean {
  return (
    name.length > 0 &&
    name !== "." &&
    name !== ".." &&
    !name.includes("/") &&
    !name.includes("\\") &&
    !name.includes(":") &&
    !name.includes("\0")
  );
}
