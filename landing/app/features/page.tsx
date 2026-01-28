import { Metadata } from "next";

export const metadata: Metadata = {
  title: "Features | Soma26",
  description: "Explore the modes of Soma26: Focus, Relax, and Sleep.",
};

export default function FeaturesPage() {
  const features = [
    {
      title: "Deep Focus",
      description:
        "Enhance concentration and productivity with beta and gamma waves. Eliminate distractions and enter a flow state effortlessly.",
      icon: (
        <svg
          xmlns="http://www.w3.org/2000/svg"
          className="w-8 h-8"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <circle cx="12" cy="12" r="10" />
          <circle cx="12" cy="12" r="6" />
          <circle cx="12" cy="12" r="2" />
        </svg>
      ),
      color: "from-blue-400 to-indigo-500",
    },
    {
      title: "Stress Relief",
      description:
        "Wash away anxiety with alpha and theta waves. Promote deep relaxation and mental clarity after a long day.",
      icon: (
        <svg
          xmlns="http://www.w3.org/2000/svg"
          className="w-8 h-8"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="M12 22c5.523 0 10-4.477 10-10S17.523 2 12 2 2 6.477 2 12s4.477 10 10 10z" />
          <path d="M8 14s1.5 2 4 2 4-2 4-2" />
          <line x1="9" y1="9" x2="9.01" y2="9" />
          <line x1="15" y1="9" x2="15.01" y2="9" />
        </svg>
      ),
      color: "from-teal-400 to-emerald-500",
    },
    {
      title: "Better Sleep",
      description:
        "Drift into deep, restorative sleep with delta waves. Overcome insomnia and wake up feeling refreshed.",
      icon: (
        <svg
          xmlns="http://www.w3.org/2000/svg"
          className="w-8 h-8"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
        </svg>
      ),
      color: "from-indigo-400 to-purple-500",
    },
  ];

  return (
    <div className="flex flex-col items-center justify-center min-h-screen p-8 sm:p-20 font-[family-name:var(--font-geist-sans)]">
      <main className="flex flex-col gap-12 items-center text-center max-w-6xl w-full z-10">
        <div className="space-y-4 max-w-3xl">
          <h1 className="text-4xl sm:text-6xl font-bold tracking-tight text-white">
            Tailored for your{" "}
            <span className="text-transparent bg-clip-text bg-gradient-to-r from-indigo-400 to-purple-400">
              Mind
            </span>
          </h1>
          <p className="text-lg text-slate-400">
            Whether you need to crunch numbers, unwind, or sleep, Soma26 creates
            the perfect sonic environment for your brain.
          </p>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-8 w-full mt-8">
          {features.map((feature, index) => (
            <div
              key={index}
              className="flex flex-col items-start p-8 rounded-3xl border border-slate-800 bg-slate-900/40 backdrop-blur-sm hover:bg-slate-900/60 transition-colors text-left group"
            >
              <div
                className={`p-3 rounded-2xl bg-gradient-to-br ${feature.color} text-white mb-6 shadow-lg`}
              >
                {feature.icon}
              </div>
              <h3 className="text-2xl font-bold text-white mb-3">
                {feature.title}
              </h3>
              <p className="text-slate-400 leading-relaxed">
                {feature.description}
              </p>
            </div>
          ))}
        </div>

        <div className="w-full h-px bg-gradient-to-r from-transparent via-slate-800 to-transparent my-8" />

        <div className="flex flex-col sm:flex-row gap-4">
          <a
            href="https://app.soma26.com"
            className="text-indigo-400 hover:text-indigo-300 font-medium flex items-center gap-2"
          >
            Try it now <span aria-hidden="true">&rarr;</span>
          </a>
        </div>
      </main>
    </div>
  );
}
