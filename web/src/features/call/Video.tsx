// A <video> playing a MediaStream; the element stays mounted across re-renders, so playback never restarts.
import { useEffect, useRef, type VideoHTMLAttributes } from 'react';

interface VideoProps extends Omit<VideoHTMLAttributes<HTMLVideoElement>, 'ref'> {
  stream: MediaStream;
  /** Called with the element once mounted (e.g. to read its size or go fullscreen). */
  onElement?: (el: HTMLVideoElement | null) => void;
}

export function Video({ stream, muted = false, onElement, ...rest }: VideoProps) {
  const ref = useRef<HTMLVideoElement>(null);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.srcObject = stream;
    el.muted = muted; // React does not keep the `muted` attribute in sync
    el.play().catch(() => {});
  }, [stream, muted]);

  useEffect(() => {
    onElement?.(ref.current);
    return () => onElement?.(null);
  }, [onElement]);

  return <video ref={ref} autoPlay playsInline muted={muted} {...rest} />;
}
