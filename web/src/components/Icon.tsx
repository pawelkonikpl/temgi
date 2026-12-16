// Material Symbols icon; decorative, so hidden from assistive tech.

interface IconProps {
  name: string;
  className?: string;
}

export function Icon({ name, className = '' }: IconProps) {
  return <span className={`msym ${className}`.trim()} aria-hidden="true">{name}</span>;
}

/** Icon plus the text shown instead when the icon font is missing (offline). */
export function IconWithFallback({ name, fallback }: { name: string; fallback: string }) {
  return (
    <>
      <Icon name={name} />
      <span className="fallback">{fallback}</span>
    </>
  );
}
