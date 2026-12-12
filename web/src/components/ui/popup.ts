export function popupLeft(left: number, width: number, viewportWidth: number) {
  return Math.max(8, Math.min(left, viewportWidth - width - 8));
}
