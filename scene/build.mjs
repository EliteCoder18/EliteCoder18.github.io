import { copyFile, readFile, writeFile } from "node:fs/promises";
import { basename, resolve } from "node:path";

import { build } from "esbuild";

const directory = process.env.TRUNK_STAGING_DIR;
if (!directory) throw new Error("Run the scene build through Trunk.");

const { metafile } = await build({
  entryPoints: ["scene/story.mjs"],
  outdir: directory,
  entryNames: "story-[hash]",
  bundle: true,
  minify: true,
  format: "esm",
  splitting: true,
  target: ["es2022"],
  metafile: true,
});

const bundle = Object.entries(metafile.outputs)
  .find(([, output]) => output.entryPoint === "scene/story.mjs")?.[0];
const index = resolve(directory, "index.html");
const html = await readFile(index, "utf8");
if (!bundle || !html.includes("__STORY_BUNDLE__")) throw new Error("Missing story bundle or HTML marker.");

await writeFile(index, html.replace("__STORY_BUNDLE__", basename(bundle)));
await copyFile("node_modules/three/LICENSE", resolve(directory, "THREE-LICENSE.txt"));
