const KEY = 'rsx-sidebar-width';
export const MIN_WIDTH = 180;
export const MAX_WIDTH = 520;
export const DEFAULT_WIDTH = 250;
const KEY_STEP = 20;

export function clampWidth(w) {
  if (!Number.isFinite(w)) return DEFAULT_WIDTH;
  return Math.round(Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, w)));
}

export const widthFromPointer = ({ clientX, left }) => clampWidth(clientX - left);

function load() {
  try {
    return clampWidth(Number(window.localStorage.getItem(KEY)) || DEFAULT_WIDTH);
  } catch {
    return DEFAULT_WIDTH;
  }
}

function save(w) {
  try {
    window.localStorage.setItem(KEY, String(w));
  } catch {
    // Storage can be blocked (private windows); the width still applies until the next load.
  }
}

export function mountResize(layout) {
  const handle = document.createElement('div');
  handle.className = 'sidebar-resize';
  handle.tabIndex = 0;
  handle.setAttribute('role', 'separator');
  handle.setAttribute('aria-orientation', 'vertical');
  handle.setAttribute('aria-label', 'Resize the sidebar');
  handle.setAttribute('aria-valuemin', MIN_WIDTH);
  handle.setAttribute('aria-valuemax', MAX_WIDTH);
  handle.title = 'Drag to resize, double-click to reset';
  layout.appendChild(handle);

  const current = () => Number(handle.getAttribute('aria-valuenow'));
  const apply = (w, persist = true) => {
    layout.style.setProperty('--side-w', `${w}px`);
    handle.setAttribute('aria-valuenow', w);
    if (persist) save(w);
  };
  apply(load(), false);

  handle.addEventListener('pointerdown', (e) => {
    e.preventDefault();
    handle.setPointerCapture?.(e.pointerId);
    layout.classList.add('resizing');
    const move = (ev) => apply(widthFromPointer({ clientX: ev.clientX, left: layout.getBoundingClientRect().left }), false);
    const up = () => {
      layout.classList.remove('resizing');
      handle.removeEventListener('pointermove', move);
      save(current());
    };
    handle.addEventListener('pointermove', move);
    handle.addEventListener('pointerup', up, { once: true });
    handle.addEventListener('pointercancel', up, { once: true });
  });

  handle.addEventListener('dblclick', () => apply(DEFAULT_WIDTH));
  handle.addEventListener('keydown', (e) => {
    const step = { ArrowLeft: -KEY_STEP, ArrowRight: KEY_STEP }[e.key];
    if (!step) return;
    e.preventDefault();
    apply(clampWidth(current() + step));
  });
}
