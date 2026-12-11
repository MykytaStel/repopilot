export function parseIdentifier(value) {
  if (typeof value !== "string" || !/^\d+$/.test(value)) {
    throw new TypeError("identifier must contain ASCII digits only");
  }
  const parsed = Number(value);
  if (!Number.isSafeInteger(parsed)) throw new RangeError("identifier is out of range");
  return parsed;
}
