export function parseIdentifier(value) {
  if (typeof value !== "string") throw new TypeError("identifier must be a string");
  const parsed = Number.parseInt(value, 10);
  if (!Number.isSafeInteger(parsed)) throw new RangeError("identifier is out of range");
  return parsed;
}
