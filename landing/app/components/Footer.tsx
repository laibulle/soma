import { Locale, translations } from "../data/translations";

export default function Footer({ locale }: { locale: Locale }) {
  const t = translations[locale].footer;

  return (
    <footer className="flex flex-col gap-4 items-center justify-center text-slate-500 text-sm z-10 w-full py-8">
      <div className="w-full max-w-6xl h-px bg-gradient-to-r from-transparent via-slate-800 to-transparent mb-4" />
      <p>
        {t.copy}{" "}
        <a
          href="https://www.bailleul.dev"
          className="text-slate-400 hover:text-white transition-colors"
        >
          Guillaume Bailleul
        </a>
      </p>
    </footer>
  );
}
