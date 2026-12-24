import {getCurrentWindow} from '@tauri-apps/api/window';
import {bindModalDrag} from './modal-drag';
export function modalWindowDrag(node: HTMLElement) {
  return bindModalDrag(node, () => getCurrentWindow().startDragging(), error => console.warn('GameDraw: window drag unavailable',error));
}
