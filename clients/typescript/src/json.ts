import { GGenError } from "./errors.ts";

/** `value`, which holds a request, as JSON; refuses NaN and Infinity, which `JSON.stringify` writes as null. */
export function requestJson(value: unknown): string {
  try {
    return JSON.stringify(value, (key, item: unknown) => {
      if (typeof item === "number" && !Number.isFinite(item)) {
        throw new RangeError(`${key}: ${item} is not a JSON number`);
      }
      return item;
    });
  } catch (cause) {
    throw new GGenError("INPUT_INVALID", `request: ${String(cause)}`, { cause });
  }
}
