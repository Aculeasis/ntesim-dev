import { popupLeft } from './popup';
import { useLayoutEffect, useRef, type ReactNode } from 'react';

// Keep choices in the top layer, including inside the scrollable build dialog.
export function ChoicePopover({
  anchor,
  align = 'start',
  label,
  children,
  onClose,
  className,
}: {
  anchor: HTMLButtonElement;
  align?: 'start' | 'end';
  label: string;
  children: ReactNode;
  onClose: () => void;
  className: string;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const close = useRef(onClose);
  useLayoutEffect(() => {
    close.current = onClose;
  });
  useLayoutEffect(() => {
    const menu = ref.current!;
    menu.showPopover();
    function position() {
      const rect = anchor.getBoundingClientRect();
      const above = rect.top - 14,
        below = innerHeight - rect.bottom - 14;
      if (!anchor.isConnected || !rect.height || rect.bottom < 0 || rect.top > innerHeight) {
        close.current();
        return;
      }
      menu.style.maxHeight =
        Math.max(0, Math.min(innerHeight * 0.48, Math.max(above, below), 360)) + 'px';
      const left = align === 'end' ? rect.right - menu.offsetWidth : rect.left;
      menu.style.left = popupLeft(left, menu.offsetWidth, innerWidth) + 'px';
      menu.style.top =
        (below >= menu.offsetHeight || below >= above
          ? rect.bottom + 6
          : rect.top - menu.offsetHeight - 6) + 'px';
    }
    position();
    const selected =
      menu.querySelector('button[aria-pressed=true]') ?? menu.querySelector('button');
    if (selected instanceof HTMLElement) {
      selected.focus({ preventScroll: true });
      menu.scrollTop = Math.max(0, selected.offsetTop - menu.clientHeight / 2);
    }
    function outside(e: Event) {
      if (e.target instanceof Node && !menu.contains(e.target) && !anchor.contains(e.target))
        close.current();
    }
    document.addEventListener('pointerdown', outside, true);
    document.addEventListener('focusin', outside);
    document.addEventListener('scroll', position, true);
    window.addEventListener('resize', position);
    return () => {
      document.removeEventListener('pointerdown', outside, true);
      document.removeEventListener('focusin', outside);
      document.removeEventListener('scroll', position, true);
      window.removeEventListener('resize', position);
      if (menu.contains(document.activeElement)) anchor.focus({ preventScroll: true });
      menu.hidePopover();
    };
  }, [anchor, align]);
  return (
    <div
      ref={ref}
      popover="manual"
      role="dialog"
      aria-label={label}
      className={'choice-popover ' + className}
      onKeyDown={(e) => {
        if (e.key === 'Escape') {
          e.stopPropagation();
          e.preventDefault();
          onClose();
          return;
        }
        if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key)) return;
        e.preventDefault();
        const buttons = Array.from(e.currentTarget.querySelectorAll('button'));
        const i = buttons.findIndex((b) => b === document.activeElement);
        const next =
          e.key === 'Home'
            ? 0
            : e.key === 'End'
              ? buttons.length - 1
              : (i + buttons.length + (e.key === 'ArrowDown' ? 1 : -1)) % buttons.length;
        buttons[next]?.focus();
      }}
    >
      {children}
    </div>
  );
}
