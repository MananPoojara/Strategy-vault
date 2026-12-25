/** The mouse wheel and an up/down swipe always move the page, never the chart (user, 25 Dec 2026).
 * Zoom: the range buttons, or drag the date axis; drag the chart to move it. */
export const PAGE_KEEPS_WHEEL = {
  handleScroll: { mouseWheel: false, vertTouchDrag: false },
  handleScale: { mouseWheel: false, axisPressedMouseMove: { time: true, price: false } },
};
/** In full screen there is no page to scroll, so there the wheel zooms the chart. */
export const wheelZoom = (on: boolean) => ({ handleScroll: { mouseWheel: on }, handleScale: { mouseWheel: on } });
