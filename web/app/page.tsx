import SomaController from "./components/SomaPlayer";
import InstallPWA from "./components/InstallPWA";
import ScienceExplanation from "./components/ScienceExplanation";

export default function Home() {
  return (
    <div className="grid grid-rows-[20px_1fr_20px] items-center justify-items-center min-h-screen p-8 pb-20 gap-16 sm:p-20 font-[family-name:var(--font-geist-sans)] bg-slate-950 text-slate-100">
      <main className="flex flex-col gap-8 row-start-2 items-center sm:items-start">
        <SomaController />
      </main>
      <InstallPWA />
      <footer className="row-start-3 flex gap-6 flex-wrap items-center justify-center text-slate-500 text-sm">
        <p>
          Crafted with love ❤️ by{" "}
          <a
            href="https://www.base59.dev"
            target="_blank"
            rel="noopener noreferrer"
            className="text-indigo-400 hover:text-indigo-300 transition-colors font-medium"
          >
            Base59
          </a>
        </p>
        <a
          href="/en/privacy"
          className="text-slate-500 hover:text-slate-300 transition-colors"
        >
          Privacy
        </a>
        <ScienceExplanation />
      </footer>
    </div>
  );
}
