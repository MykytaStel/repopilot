export function discountFor(subtotal, percent) {
  return subtotal * (1 - percent / 100);
}
