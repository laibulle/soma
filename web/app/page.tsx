import SomaController from "./components/SomaPlayer";
import InstallPWA from "./components/InstallPWA";
import ScienceExplanation from "./components/ScienceExplanation";
import SynapticBackground from "./components/SynapticBackground";
import { getLocale } from "./data/get-locale";
import { translations } from "./data/translations";

export default async function Home() {
  const locale = await getLocale();
  const t = translations[locale];

  return (
    <div className="grid grid-rows-[20px_1fr_20px] items-center justify-items-center min-h-screen p-8 pb-20 gap-16 sm:p-20 font-[family-name:var(--font-geist-sans)] text-slate-100">
      <SynapticBackground />
      <main className="flex flex-col gap-8 row-start-2 items-center sm:items-start">
        <SomaController locale={locale} />
      </main>
      <InstallPWA locale={locale} />
      <footer className="row-start-3 flex flex-col gap-4 items-center justify-center text-slate-500 text-sm">
        <p>
          © 2026 — {t.craftedWithLove}{" "}
          <a
            href="https://www.bailleul.dev"
            target="_blank"
            rel="noopener noreferrer"
            className="text-indigo-400 hover:text-indigo-300 transition-colors font-medium"
          >
            Guillaume Bailleul
          </a>
        </p>
        <div className="flex gap-6 items-center">
          <a
            href="/privacy"
            className="text-slate-500 hover:text-slate-300 transition-colors"
          >
            {t.privacy}
          </a>
          <ScienceExplanation locale={locale} />
        </div>
      </footer>
    </div>
  );
}
