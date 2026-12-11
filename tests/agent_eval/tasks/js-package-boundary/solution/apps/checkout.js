import { discountFor } from "@northstar/pricing";

export function checkoutTotal(subtotal, percent) {
  return discountFor(subtotal, percent);
}
