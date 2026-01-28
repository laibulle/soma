import { Metadata } from "next";
import { GlassCard } from "../../components/ui/GlassCard";
import { Locale, translations } from "../../data/translations";

export async function generateMetadata({ params }: { params: Promise<{ locale: string }> }): Promise<Metadata> {
  const { locale: localeStr } = await params;
  const locale = localeStr as Locale;
  const t = translations[locale].metadata.science;
  return {
    title: t.title,
    description: t.description,
  };
}

export default async function SciencePage({ params }: { params: Promise<{ locale: string }> }) {
  const { locale: localeStr } = await params;
  const locale = localeStr as Locale;
  const t = translations[locale].science;

  return (
    <div className="flex flex-col items-center justify-center min-h-[calc(100vh-140px)] p-8 sm:p-20 font-[family-name:var(--font-geist-sans)]">
      <main className="flex flex-col gap-16 items-center max-w-4xl w-full z-10">
        <div className="text-center space-y-6">
          <h1 className="text-4xl sm:text-6xl font-bold tracking-tight text-white">
            {t.title} <span className="text-transparent bg-clip-text bg-gradient-to-r from-teal-400 to-emerald-400">{t.titleHighlight}</span>
          </h1>
          <p className="text-xl text-slate-400 max-w-2xl mx-auto">
            {t.subtitle}
          </p>
        </div>

        <div className="grid gap-12 w-full">
          <section className="flex flex-col md:flex-row gap-8 items-center">
            <div className="flex-1 space-y-4">
              <h2 className="text-2xl font-bold text-white">{t.howItWorksTitle}</h2>
              <p className="text-slate-300 leading-relaxed">
                {t.howItWorksDesc}
              </p>
            </div>
            <GlassCard className="flex-1 p-8 h-full flex items-center justify-center">
               {/* Abstract visual for entrainment */}
               <div className="flex items-center justify-center gap-2 h-32">
                 <div className="w-2 h-16 bg-slate-600 rounded-full animate-pulse" style={{ animationDuration: '1s' }}></div>
                 <div className="w-2 h-24 bg-slate-500 rounded-full animate-pulse" style={{ animationDuration: '1.2s' }}></div>
                 <div className="w-2 h-12 bg-slate-700 rounded-full animate-pulse" style={{ animationDuration: '0.8s' }}></div>
                 <div className="w-2 h-20 bg-emerald-500 rounded-full animate-pulse" style={{ animationDuration: '1s' }}></div>
                 <div className="w-2 h-14 bg-slate-700 rounded-full animate-pulse" style={{ animationDuration: '0.9s' }}></div>
               </div>
            </GlassCard>
          </section>

          <section className="flex flex-col md:flex-row-reverse gap-8 items-center">
            <div className="flex-1 space-y-4">
              <h2 className="text-2xl font-bold text-white">{t.frequenciesTitle}</h2>
              <ul className="space-y-4 text-slate-300">
                <li className="flex gap-3">
                  <span className="w-12 font-bold text-indigo-400">Beta</span>
                  <span>{t.beta}</span>
                </li>
                <li className="flex gap-3">
                  <span className="w-12 font-bold text-teal-400">Alpha</span>
                  <span>{t.alpha}</span>
                </li>
                <li className="flex gap-3">
                  <span className="w-12 font-bold text-purple-400">Theta</span>
                  <span>{t.theta}</span>
                </li>
                 <li className="flex gap-3">
                  <span className="w-12 font-bold text-blue-400">Delta</span>
                  <span>{t.delta}</span>
                </li>
              </ul>
            </div>
            <GlassCard className="flex-1 p-8 h-full flex items-center justify-center">
               {/* Frequency visual */}
                <svg viewBox="0 0 200 100" className="w-full h-full stroke-current text-indigo-500/50" fill="none" strokeWidth="2">
                    <path d="M0 50 Q 25 10, 50 50 T 100 50 T 150 50 T 200 50" />
                    <path d="M0 50 Q 25 90, 50 50 T 100 50 T 150 50 T 200 50" className="text-teal-500/50" style={{ transform: 'translateY(10px)' }}/>
                </svg>
            </GlassCard>
          </section>
        </div>
      </main>
    </div>
  );
}