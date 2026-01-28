interface GlassCardProps {
  children: React.ReactNode;
  className?: string;
}

export function GlassCard({ children, className = "" }: GlassCardProps) {
  return (
    <div
      className={`
        relative overflow-hidden
        bg-white/5 backdrop-blur-xl 
        border border-white/10
        shadow-[0_8px_32px_0_rgba(0,0,0,0.37)]
        rounded-2xl
        hover:bg-white/10 hover:border-white/20 hover:scale-[1.02]
        transition-all duration-300 ease-out
        ${className}
      `}
    >
      <div className="absolute inset-0 bg-gradient-to-tr from-white/5 to-transparent opacity-0 hover:opacity-100 transition-opacity duration-500 pointer-events-none" />
      {children}
    </div>
  );
}
