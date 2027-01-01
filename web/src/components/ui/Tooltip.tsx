import { popupLeft } from './popup';
import { useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

export function tooltipLayout({
  host,
  box,
  viewport,
}: {
  host: { left: number; top: number; bottom: number };
  box: { width: number; height: number };
  viewport: { width: number; height: number };
}): { left: number; top: number } {
  const fitsBelow = host.bottom + box.height + 8 <= viewport.height - 8;
  const above = host.top - box.height - 8;
  return {
    left: popupLeft(host.left, box.width, viewport.width),
    top: fitsBelow
      ? Math.max(8, host.bottom + 8)
      : above >= 8
        ? above
        : Math.max(8, viewport.height - box.height - 8),
  };
}

export function Tooltip({ label, children }: { label: string; children?: ReactNode }) {
  const ref = useRef<HTMLSpanElement>(null),
    popup = useRef<HTMLDivElement>(null),
    id = useId();
  const [target, setTarget] = useState<HTMLElement | null>(null);
  const [position, setPosition] = useState<{ left: number; top: number } | null>(null);

  useEffect(() => {
    const host = ref.current?.closest<HTMLElement>('.hint,.stat-row');
    if (!host) return;
    let anchor: DOMRect | undefined;
    let activated = false;
    const hide = () => {
      anchor = undefined;
      setTarget(null);
      setPosition(null);
      host.removeAttribute('aria-describedby');
    };
    const show = () => {
      anchor = host.getBoundingClientRect();
      setTarget(host);
      host.setAttribute('aria-describedby', id);
    };
    const activate = () => {
      // Passive hints keep their focus tooltip after a touch-generated click.
      if (!host.matches('button')) return;
      activated = true;
      hide();
    };
    const hover = () => {
      if (!activated) show();
    };
    const move = () => {
      if (!activated) return;
      activated = false;
      show();
    };
    const focus = (event: FocusEvent) => {
      // Restoring a closed modal's opener is not a new tooltip interaction.
      if (
        event.relatedTarget instanceof Element &&
        event.relatedTarget.closest('dialog:not([open])')
      )
        return;
      activated = false;
      show();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === 'Escape') hide();
    };
    const scroll = () => {
      // Automatic scrolling can precede focus or affect an unrelated panel.
      if (!anchor) return;
      const { left, top } = host.getBoundingClientRect();
      if (left !== anchor.left || top !== anchor.top) hide();
    };
    host.addEventListener('pointerenter', hover);
    // Modal removal can synthesize pointerenter without any actual movement.
    host.addEventListener('pointermove', move);
    host.addEventListener('pointerleave', hide);
    host.addEventListener('focusin', focus);
    host.addEventListener('focusout', hide);
    host.addEventListener('click', activate);
    document.addEventListener('keydown', key);
    document.addEventListener('scroll', scroll, true);
    window.addEventListener('resize', hide);
    return () => {
      host.removeEventListener('pointerenter', hover);
      host.removeEventListener('pointermove', move);
      host.removeEventListener('pointerleave', hide);
      host.removeEventListener('focusin', focus);
      host.removeEventListener('focusout', hide);
      host.removeEventListener('click', activate);
      document.removeEventListener('keydown', key);
      document.removeEventListener('scroll', scroll, true);
      window.removeEventListener('resize', hide);
      host.removeAttribute('aria-describedby');
    };
  }, [id]);

  useLayoutEffect(() => {
    if (!target || !popup.current) return;
    setPosition(
      tooltipLayout({
        host: target.getBoundingClientRect(),
        box: popup.current.getBoundingClientRect(),
        viewport: { width: innerWidth, height: innerHeight },
      }),
    );
  }, [target, label]);

  const content = (
    <>
      <strong>{label}</strong>
      {children}
    </>
  );

  return (
    <>
      <span ref={ref} className="tooltip" role="tooltip">
        {content}
      </span>
      {target &&
        createPortal(
          <div
            ref={popup}
            id={id}
            className="floating-card-tooltip"
            role="tooltip"
            style={{
              left:
                position?.left ??
                Math.max(8, Math.min(innerWidth - 296, target.getBoundingClientRect().left)),
              top: position?.top ?? Math.max(8, target.getBoundingClientRect().bottom + 8),
              visibility: position ? undefined : 'hidden',
            }}
          >
            {content}
          </div>,
          target.closest('dialog') ?? document.body,
        )}
    </>
  );
}
