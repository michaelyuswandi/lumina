type ResizeCb = (el: HTMLElement) => void;

const listeners = new Map<Element, ResizeCb>();
let sharedRo: ResizeObserver | null = null;

function getObserver(): ResizeObserver {
  if (!sharedRo) {
    sharedRo = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const cb = listeners.get(entry.target);
        if (cb) cb(entry.target as HTMLElement);
      }
    });
  }
  return sharedRo;
}

export function observeResize(el: HTMLElement, cb: ResizeCb): () => void {
  const ro = getObserver();
  listeners.set(el, cb);
  ro.observe(el);
  return () => {
    listeners.delete(el);
    ro.unobserve(el);
  };
}
