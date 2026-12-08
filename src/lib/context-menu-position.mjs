/** Clamp the actual rendered menu, including groups and wrapped labels. */
export function contextMenuPosition(x,y,width,height,viewportWidth,viewportHeight,margin=10) {
  return {
    x: Math.max(margin, Math.min(x, viewportWidth - width - margin)),
    y: Math.max(margin, Math.min(y, viewportHeight - height - margin)),
  };
}
