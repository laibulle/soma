export type Locale = "en" | "fr";

export const translations = {
  en: {
    hero: {
      badge: "Brain Stimulation through Music",
      title: "Unlock your",
      titleHighlight: "full potential",
      description: "Soma26 uses advanced psychoacoustic algorithms to stimulate your brain frequencies. Achieve deep focus, restful sleep, and ultimate relaxation.",
      ctaStart: "Start Listening Now",
      ctaScience: "Learn the Science",
    },
    nav: {
      features: "Features",
      science: "Science",
      launch: "Launch App",
    },
    footer: {
      copy: "© 2026 Soma26 — Crafted with passion by",
    },
    features: {
      title: "Tailored for your",
      titleHighlight: "Mind",
      subtitle: "Whether you need to crunch numbers, unwind, or sleep, Soma26 creates the perfect sonic environment for your brain.",
      tryNow: "Try it now",
      focus: {
        title: "Deep Focus",
        description: "Enhance concentration and productivity with beta and gamma waves. Eliminate distractions and enter a flow state effortlessly.",
      },
      relax: {
        title: "Stress Relief",
        description: "Wash away anxiety with alpha and theta waves. Promote deep relaxation and mental clarity after a long day.",
      },
      sleep: {
        title: "Better Sleep",
        description: "Drift into deep, restorative sleep with delta waves. Overcome insomnia and wake up feeling refreshed.",
      },
    },
    science: {
      title: "Backed by",
      titleHighlight: "Neuroscience",
      subtitle: "Soma26 leverages the principle of Brainwave Entrainment to guide your mental state.",
      howItWorksTitle: "How it Works",
      howItWorksDesc: "Your brain operates at different frequencies depending on what you are doing. When you listen to rhythmic stimuli, your brain naturally synchronizes its electrical cycles to that rhythm. This is called the Frequency Following Response (FFR).",
      frequenciesTitle: "The Frequencies",
      beta: "14-30Hz. For focus, analytical thinking, and problem solving.",
      alpha: "8-14Hz. For relaxation, light meditation, and creativity.",
      theta: "4-8Hz. For deep meditation, intuition, and memory.",
      delta: "0.5-4Hz. For deep, restorative sleep and healing.",
    },
    metadata: {
      home: {
        title: "Soma26 | Brain Stimulation through Music",
        description: "Unlock your full potential with science-backed audio frequencies. Soma26 helps you focus, relax, and sleep better.",
      },
      features: {
        title: "Features | Soma26",
        description: "Explore the modes of Soma26: Focus, Relax, and Sleep.",
      },
      science: {
        title: "Science | Soma26",
        description: "The science behind Soma26's brainwave entrainment technology.",
      },
    }
  },
  fr: {
    hero: {
      badge: "Stimulation cérébrale par la musique",
      title: "Libérez votre",
      titleHighlight: "plein potentiel",
      description: "Soma26 utilise des algorithmes psychoacoustiques avancés pour stimuler vos fréquences cérébrales. Atteignez une concentration profonde, un sommeil réparateur et une relaxation ultime.",
      ctaStart: "Commencer l'écoute",
      ctaScience: "Découvrir la science",
    },
    nav: {
      features: "Fonctionnalités",
      science: "Science",
      launch: "Lancer l'app",
    },
    footer: {
      copy: "© 2026 Soma26 — Créé avec passion par",
    },
    features: {
      title: "Conçu pour votre",
      titleHighlight: "Esprit",
      subtitle: "Que vous ayez besoin de vous concentrer, de décompresser ou de dormir, Soma26 crée l'environnement sonore parfait pour votre cerveau.",
      tryNow: "Essayer maintenant",
      focus: {
        title: "Concentration profonde",
        description: "Améliorez votre concentration et votre productivité avec les ondes bêta et gamma. Éliminez les distractions et entrez dans un état de flow sans effort.",
      },
      relax: {
        title: "Réduction du stress",
        description: "Évacuez l'anxiété avec les ondes alpha et thêta. Favorisez une relaxation profonde et une clarté mentale après une longue journée.",
      },
      sleep: {
        title: "Meilleur sommeil",
        description: "Plongez dans un sommeil profond et réparateur avec les ondes delta. Surmontez l'insomnie et réveillez-vous frais et dispos.",
      },
    },
    science: {
      title: "Basé sur les",
      titleHighlight: "Neurosciences",
      subtitle: "Soma26 s'appuie sur le principe de l'entraînement des ondes cérébrales pour guider votre état mental.",
      howItWorksTitle: "Comment ça marche",
      howItWorksDesc: "Votre cerveau fonctionne à différentes fréquences selon ce que vous faites. Lorsque vous écoutez des stimuli rythmiques, votre cerveau synchronise naturellement ses cycles électriques sur ce rythme. C'est ce qu'on appelle la Réponse de Suivi en Fréquence (FFR).",
      frequenciesTitle: "Les fréquences",
      beta: "14-30Hz. Pour la concentration, la pensée analytique et la résolution de problèmes.",
      alpha: "8-14Hz. Pour la relaxation, la méditation légère et la créativité.",
      theta: "4-8Hz. Pour la méditation profonde, l'intuition et la mémoire.",
      delta: "0.5-4Hz. Pour le sommeil profond et réparateur et la récupération.",
    },
    metadata: {
      home: {
        title: "Soma26 | Stimulation cérébrale par la musique",
        description: "Libérez votre plein potentiel grâce à des fréquences audio scientifiquement prouvées. Soma26 vous aide à vous concentrer, vous détendre et mieux dormir.",
      },
      features: {
        title: "Fonctionnalités | Soma26",
        description: "Découvrez les modes de Soma26 : Concentration, Relaxation et Sommeil.",
      },
      science: {
        title: "Science | Soma26",
        description: "La science derrière la technologie d'entraînement des ondes cérébrales de Soma26.",
      },
    }
  },
};

export type TranslationKeys = typeof translations.en;
