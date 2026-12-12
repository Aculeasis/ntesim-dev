import { popupLeft } from '../../components/ui/popup';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

export function EventTooltip({
  id,
  anchor,
  timestamp,
  detail,
  onClose,
}: {
  id: string;
  anchor: HTMLElement;
  timestamp: string;
  detail: string;
  onClose: () => void;
}) {
  const popup = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState({ left: 8, top: 8 });
  useLayoutEffect(() => {
    const box = popup.current!.getBoundingClientRect();
    const host = anchor.getBoundingClientRect();
    const above = host.top - box.height - 8;
    setPosition({
      left: popupLeft(host.left, box.width, innerWidth),
      top: Math.max(
        8,
        Math.min(above >= 8 ? above : host.bottom + 8, innerHeight - box.height - 8),
      ),
    });
  }, [anchor, timestamp, detail]);
  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (event.key === 'Escape') onClose();
    };
    document.addEventListener('keydown', key);
    document.addEventListener('scroll', onClose, true);
    window.addEventListener('resize', onClose);
    return () => {
      document.removeEventListener('keydown', key);
      document.removeEventListener('scroll', onClose, true);
      window.removeEventListener('resize', onClose);
    };
  }, [onClose]);
  return createPortal(
    <div ref={popup} id={id} className="event-detail" role="tooltip" style={position}>
      <strong>{timestamp}</strong>
      {detail}
    </div>,
    document.body,
  );
}
