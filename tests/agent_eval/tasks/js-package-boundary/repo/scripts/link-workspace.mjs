import { mkdir, symlink } from "node:fs/promises";

const link = "node_modules/@northstar/pricing";
await mkdir("node_modules/@northstar", { recursive: true });
try {
  await symlink("../../packages/pricing", link, "dir");
} catch (error) {
  if (error.code !== "EEXIST") throw error;
}
