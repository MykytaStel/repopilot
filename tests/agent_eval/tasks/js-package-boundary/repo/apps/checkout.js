import { discountFor } from "../../packages/pricing/src/discount.js";

export function checkoutTotal(subtotal, percent) {
  return discountFor(subtotal, percent);
}
