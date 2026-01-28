export default function Footer() {
  return (
    <footer className="flex flex-col gap-4 items-center justify-center text-slate-500 text-sm z-10 w-full py-8">
      <div className="w-full max-w-6xl h-px bg-gradient-to-r from-transparent via-slate-800 to-transparent mb-4" />
      <p>
        © 2026 Soma26 — Crafted with passion by{" "}
        <a
          href="https://www.base59.dev"
          className="text-slate-400 hover:text-white transition-colors"
        >
          Base59
        </a>
      </p>
    </footer>
  );
}
