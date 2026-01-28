'use client';

import { useState, useEffect } from 'react';
import { createPortal } from 'react-dom';

export default function ScienceExplanation({ iconOnly = false }: { iconOnly?: boolean }) {
  const [isOpen, setIsOpen] = useState(false);
  const [mounted, setMounted] = useState(false);

  useEffect(() => {
    setMounted(true);
    if (isOpen) {
      document.body.style.overflow = 'hidden';
    } else {
      document.body.style.overflow = 'unset';
    }
    return () => {
      document.body.style.overflow = 'unset';
    };
  }, [isOpen]);

  const modalContent = (
    <div className="fixed inset-0 z-[99999] flex items-center justify-center p-4 bg-black/90 backdrop-blur-md">
      <div className="bg-slate-900 border border-slate-800 p-8 rounded-3xl max-w-2xl w-full shadow-[0_0_50px_rgba(99,102,241,0.2)] relative overflow-y-auto max-h-[90vh] animate-in fade-in zoom-in duration-200">
        <button
          onClick={() => setIsOpen(false)}
          className="absolute top-4 right-4 text-slate-400 hover:text-white transition-colors"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            width="24"
            height="24"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <line x1="18" y1="6" x2="6" y2="18" />
            <line x1="6" y1="6" x2="18" y2="18" />
          </svg>
        </button>

        <h2 className="text-2xl font-bold mb-4 text-indigo-400">The Science of Soma</h2>
        
        <div className="space-y-4 text-slate-300 leading-relaxed">
          <section>
            <h3 className="text-lg font-semibold text-white mb-1">It's Not Magic, It's Physics</h3>
            <p>
              Soma uses <strong>Neural Entrainment</strong>. Just as your heart rate speeds up when you run, your brainwaves naturally synchronize with external rhythmic patterns.
            </p>
          </section>

          <section>
            <h3 className="text-lg font-semibold text-white mb-1">Amplitude Modulation (AM)</h3>
            <p>
              Unlike basic "binaural beats," Soma uses precise <strong>volume pulsations</strong>. For focus, we modulate the sound at 16 Hz. This creates a clear signal that your brain's auditory cortex can lock onto much more effectively.
            </p>
          </section>

          <section>
            <h3 className="text-lg font-semibold text-white mb-1">Proven by Research</h3>
            <p>
              A 2024 study published in <em>Nature Communications Biology</em> (funded by the National Science Foundation) used MRI and EEG to prove that this specific type of modulated music:
            </p>
            <ul className="list-disc ml-5 mt-2 space-y-1">
              <li>Increases activity in brain networks related to <strong>attention</strong>.</li>
              <li>Effectively synchronizes brainwaves (phase-locking).</li>
              <li>Is particularly beneficial for individuals with <strong>ADHD</strong> symptoms.</li>
            </ul>
          </section>

          <section>
            <h3 className="text-lg font-semibold text-white mb-1">Zero Distraction</h3>
            <p>
              Standard music is designed to grab your attention with hooks and surprises. Soma's algorithm is engineered for <strong>Salience Reduction</strong>—it removes these distractions, providing a rich soundscape that fades into the background while keeping your brain engaged.
            </p>
          </section>
        </div>

        <div className="mt-8 pt-4 border-t border-slate-800 text-center">
          <button
            onClick={() => setIsOpen(false)}
            className="bg-indigo-600 hover:bg-indigo-700 text-white font-bold py-2 px-8 rounded-full transition-colors"
          >
            Got it
          </button>
        </div>
      </div>
    </div>
  );

  return (
    <>
      <button
        onClick={() => setIsOpen(true)}
        className={`${
          iconOnly 
            ? "p-2 rounded-full hover:bg-slate-800 text-slate-400 hover:text-indigo-400 transition-all" 
            : "text-indigo-400 hover:text-indigo-300 transition-colors text-sm font-medium flex items-center gap-1"
        }`}
        title="The Science of Soma"
      >
        <svg
          xmlns="http://www.w3.org/2000/svg"
          width={iconOnly ? 22 : 16}
          height={iconOnly ? 22 : 16}
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="M9.5 2A2.5 2.5 0 0 1 12 4.5v15a2.5 2.5 0 0 1-4.96.44 2.5 2.5 0 0 1-2.96-3.08 3 3 0 0 1-.34-5.58 2.5 2.5 0 0 1 1.32-4.24 2.5 2.5 0 0 1 4.44-2.54Z" />
          <path d="M14.5 2A2.5 2.5 0 0 0 12 4.5v15a2.5 2.5 0 0 0 4.96.44 2.5 2.5 0 0 0 2.96-3.08 3 3 0 0 0 .34-5.58 2.5 2.5 0 0 0-1.32-4.24 2.5 2.5 0 0 0-4.44-2.54Z" />
        </svg>
        {!iconOnly && "The Science"}
      </button>

      {isOpen && mounted && createPortal(modalContent, document.body)}
    </>
  );
}
