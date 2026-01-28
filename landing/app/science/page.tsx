import { Metadata } from "next";

export const metadata: Metadata = {
  title: "Science | Soma26",
  description: "The science behind Soma26's brainwave entrainment technology.",
};

export default function SciencePage() {
  return (
    <div className="flex flex-col items-center justify-center min-h-screen p-8 sm:p-20 font-[family-name:var(--font-geist-sans)]">
      <main className="flex flex-col gap-16 items-center max-w-4xl w-full z-10">
        <div className="text-center space-y-6">
          <h1 className="text-4xl sm:text-6xl font-bold tracking-tight text-white">
            Backed by <span className="text-transparent bg-clip-text bg-gradient-to-r from-teal-400 to-emerald-400">Neuroscience</span>
          </h1>
          <p className="text-xl text-slate-400 max-w-2xl mx-auto">
            Soma26 leverages the principle of <strong>Brainwave Entrainment</strong> to guide your mental state.
          </p>
        </div>

        <div className="grid gap-12 w-full">
          <section className="flex flex-col md:flex-row gap-8 items-center">
            <div className="flex-1 space-y-4">
              <h2 className="text-2xl font-bold text-white">How it Works</h2>
              <p className="text-slate-400 leading-relaxed">
                Your brain operates at different frequencies depending on what you are doing. 
                When you listen to rhythmic stimuli, your brain naturally synchronizes its electrical cycles to that rhythm. 
                This is called the <em>Frequency Following Response (FFR)</em>.
              </p>
            </div>
            <div className="flex-1 p-8 rounded-2xl border border-slate-800 bg-slate-900/30">
               {/* Abstract visual for entrainment */}
               <div className="flex items-center justify-center gap-2 h-32">
                 <div className="w-2 h-16 bg-slate-600 rounded-full animate-pulse" style={{ animationDuration: '1s' }}></div>
                 <div className="w-2 h-24 bg-slate-500 rounded-full animate-pulse" style={{ animationDuration: '1.2s' }}></div>
                 <div className="w-2 h-12 bg-slate-700 rounded-full animate-pulse" style={{ animationDuration: '0.8s' }}></div>
                 <div className="w-2 h-20 bg-emerald-500 rounded-full animate-pulse" style={{ animationDuration: '1s' }}></div>
                 <div className="w-2 h-14 bg-slate-700 rounded-full animate-pulse" style={{ animationDuration: '0.9s' }}></div>
               </div>
            </div>
          </section>

          <section className="flex flex-col md:flex-row-reverse gap-8 items-center">
            <div className="flex-1 space-y-4">
              <h2 className="text-2xl font-bold text-white">The Frequencies</h2>
              <ul className="space-y-4 text-slate-400">
                <li className="flex gap-3">
                  <span className="w-12 font-bold text-indigo-400">Beta</span>
                  <span>14-30Hz. For focus, analytical thinking, and problem solving.</span>
                </li>
                <li className="flex gap-3">
                  <span className="w-12 font-bold text-teal-400">Alpha</span>
                  <span>8-14Hz. For relaxation, light meditation, and creativity.</span>
                </li>
                <li className="flex gap-3">
                  <span className="w-12 font-bold text-purple-400">Theta</span>
                  <span>4-8Hz. For deep meditation, intuition, and memory.</span>
                </li>
                 <li className="flex gap-3">
                  <span className="w-12 font-bold text-blue-400">Delta</span>
                  <span>0.5-4Hz. For deep, restorative sleep and healing.</span>
                </li>
              </ul>
            </div>
            <div className="flex-1 p-8 rounded-2xl border border-slate-800 bg-slate-900/30">
               {/* Frequency visual */}
                <svg viewBox="0 0 200 100" className="w-full h-full stroke-current text-indigo-500/50" fill="none" strokeWidth="2">
                    <path d="M0 50 Q 25 10, 50 50 T 100 50 T 150 50 T 200 50" />
                    <path d="M0 50 Q 25 90, 50 50 T 100 50 T 150 50 T 200 50" className="text-teal-500/50" style={{ transform: 'translateY(10px)' }}/>
                </svg>
            </div>
          </section>
        </div>
      </main>
    </div>
  );
}
