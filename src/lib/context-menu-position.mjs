/** Clamp the actual rendered menu, including groups and wrapped labels. */
export function contextMenuPosition(x,y,width,height,viewportWidth,viewportHeight,margin=10) {
  return {
    x: Math.max(margin, Math.min(x, viewportWidth - width - margin)),
    y: Math.max(margin, Math.min(y, viewportHeight - height - margin)),
  };
}

/** Keyboard-only navigation. Ignore IME candidate keys and non-navigation keys. */
export function contextMenuNextIndex(key,index,count) {
  if (!Number.isInteger(count) || count <= 0) return -1;
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  if (key === 'ArrowDown') return (index + 1) % count;
  if (key === 'ArrowUp') return index <= 0 ? count - 1 : index - 1;
  return -1;
}
/** Keep focus visible inside the menu without scrolling the surrounding view. */
export function focusContextMenuItem(menu,item) {
  if (!menu || !item) return;
  item.focus({preventScroll:true});
  if (menu.ownerDocument.activeElement !== item) return;
  const row=item.getBoundingClientRect(), box=menu.getBoundingClientRect();
  const top=box.top+menu.clientTop+4, bottom=box.top+menu.clientTop+menu.clientHeight-4;
  if (row.top < top || row.height > bottom-top) menu.scrollTop += row.top-top;
  else if (row.bottom > bottom) menu.scrollTop += row.bottom-bottom;
}
