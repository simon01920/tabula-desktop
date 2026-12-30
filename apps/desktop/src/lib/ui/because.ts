/** For a control that does nothing yet: it stays reachable, and says why on focus, on hover and to screen readers. */
export const because = (reason?: string) =>
  reason ? { "aria-disabled": true as const, "aria-description": reason, "data-tip": reason } : {};
