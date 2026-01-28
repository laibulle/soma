import Image from "next/image";
import Link from "next/link";

export default function Home() {
  return (
    <div className="relative flex flex-col items-center justify-center min-h-[calc(100vh-140px)] p-8 sm:p-20 font-[family-name:var(--font-geist-sans)] overflow-hidden">
      {/* Decorative background element */}
      <div className="absolute top-0 left-1/2 -translate-x-1/2 w-full h-full max-w-6xl pointer-events-none -z-10">
        <div className="absolute top-[-10%] left-[-10%] w-[40%] h-[40%] bg-indigo-500/10 rounded-full blur-[120px]" />
        <div className="absolute bottom-[10%] right-[-5%] w-[30%] h-[30%] bg-purple-500/10 rounded-full blur-[100px]" />
      </div>

      <main className="flex flex-col gap-12 items-center text-center max-w-4xl z-10">
        <div className="space-y-4">
          <div className="inline-block px-3 py-1 rounded-full border border-indigo-500/30 bg-indigo-500/5 text-indigo-400 text-xs font-semibold tracking-wide uppercase">
            Brain Stimulation through Music
          </div>
          <h1 className="text-5xl sm:text-7xl font-bold tracking-tight text-white leading-[1.1]">
            Unlock your{" "}
            <span className="text-transparent bg-clip-text bg-gradient-to-r from-indigo-400 to-purple-400">
              full potential
            </span>
          </h1>
          <p className="text-lg sm:text-xl text-slate-400 max-w-2xl mx-auto leading-relaxed">
            Soma26 uses advanced psychoacoustic algorithms to stimulate your
            brain frequencies. Achieve deep focus, restful sleep, and ultimate
            relaxation.
          </p>
        </div>

        <div className="flex flex-col sm:flex-row gap-4 w-full sm:w-auto mt-4">
          <a
            className="flex h-14 items-center justify-center rounded-xl bg-white text-black px-10 text-base font-bold transition-all hover:bg-slate-200 active:scale-95 shadow-xl shadow-white/5"
            href="https://app.soma26.com"
          >
            Start Listening Now
          </a>
          <Link
            className="flex h-14 items-center justify-center rounded-xl border border-slate-800 bg-slate-900/50 backdrop-blur-sm text-white px-10 text-base font-semibold transition-all hover:bg-slate-800 active:scale-95"
            href="/science"
          >
            Learn the Science
          </Link>
        </div>

        {/* Mockup or Visual element */}
        <div className="relative mt-16 w-full max-w-5xl aspect-video rounded-2xl border border-slate-800 bg-slate-900/40 backdrop-blur-md overflow-hidden shadow-2xl">
          <div className="absolute inset-0 bg-gradient-to-tr from-indigo-500/5 to-transparent" />
          <div className="flex items-center justify-center h-full">
            <div className="flex gap-1 items-end h-32">
              {[0.4, 0.7, 1.0, 0.8, 0.5, 0.9, 0.6, 0.3, 0.7, 0.9, 0.5, 0.8].map(
                (h, i) => (
                  <div
                    key={i}
                    className="w-2 sm:w-4 bg-indigo-500 rounded-t-sm"
                    style={{
                      height: `${h * 100}%`,
                      animation: `music-bar 1.5s ease-in-out infinite ${i * 0.1}s`,
                    }}
                  />
                ),
              )}
            </div>
          </div>
        </div>
      </main>
    </div>
  );
}
