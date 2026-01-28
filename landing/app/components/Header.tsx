import Link from "next/link";
import { Locale, translations } from "../data/translations";

export default function Header({ locale }: { locale: Locale }) {
  const t = translations[locale].nav;

  return (
    <header className="flex w-full max-w-6xl justify-between items-center z-10 py-6 px-6 mx-auto">
      <Link href={`/${locale}`} className="text-2xl font-bold tracking-tighter text-white">
        SOMA<span className="text-indigo-500">26</span>
      </Link>
      <nav className="hidden sm:flex gap-8 text-sm font-medium text-slate-400">
        <Link href={`/${locale}/features`} className="hover:text-white transition-colors">
          {t.features}
        </Link>
        <Link href={`/${locale}/science`} className="hover:text-white transition-colors">
          {t.science}
        </Link>
        <a
          href="https://app.soma26.com"
          className="text-indigo-400 hover:text-indigo-300 transition-colors"
        >
          {t.launch}
        </a>
      </nav>
    </header>
  );
}