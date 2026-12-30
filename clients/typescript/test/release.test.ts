import { appendFile } from "node:fs/promises";
import { test } from "node:test";
import { resolveBinary } from "../src/resolver.ts";

const dir = process.env.GGEN_RESOLVE_DIR;

/**
 * Downloads the CPU binary of the server version into `$GGEN_RESOLVE_DIR` and appends
 * `GGEN_BIN=<its path>` to `$GGEN_RESOLVE_ENV`, for testing a release against it.
 */
test(
  "resolve the released binary",
  { skip: dir ? false : "GGEN_RESOLVE_DIR is not set" },
  async () => {
    const { path } = await resolveBinary({ backend: "cpu", binaryDir: dir });
    await appendFile(process.env.GGEN_RESOLVE_ENV!, `GGEN_BIN=${path}\n`);
  },
);
