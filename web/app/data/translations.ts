export type Locale = "en" | "fr";

export const translations = {
  en: {
    title: "Soma",
    subtitle: "Brain stimulation through music.",
    engineName: "Soma Audio Engine",
    engineType: "WebAssembly Synthesis",
    currentlySelected: "Currently Selected",
    waveType: "WAVE TYPE",
    beatFreq: "BEAT FREQ",
    engineReady: "● Engine Ready",
    initializing: "○ Initializing...",
    scenesTitle: "Scenes",
    changeScene: "Change Scene",
    closeMenu: "Close Menu",
    loadingScenes: "Loading scenes...",
    craftedWithLove: "Crafted with love ❤️ by",
    installApp: "Install Soma26 App",
    privacy: "Privacy Policy",
    theScience: "The Science",
    scienceTitle: "The Science of Soma",
    scienceIntroTitle: "It's Not Magic, It's Physics",
    scienceIntroBody:
      "Soma uses Neural Entrainment. Just as your heart rate speeds up when you run, your brainwaves naturally synchronize with external rhythmic patterns.",
    scienceAmTitle: "Amplitude Modulation (AM)",
    scienceAmBody:
      "Unlike basic 'binaural beats,' Soma uses precise volume pulsations. For focus, we modulate the sound at 16 Hz. This creates a clear signal that your brain's auditory cortex can lock onto much more effectively.",
    scienceResearchTitle: "Proven by Research",
    scienceResearchBody:
      "A 2024 study published in Nature Communications Biology (funded by the National Science Foundation) used MRI and EEG to prove that this specific type of modulated music:",
    scienceResearchPoint1:
      "Increases activity in brain networks related to attention.",
    scienceResearchPoint2:
      "Effectively synchronizes brainwaves (phase-locking).",
    scienceResearchPoint3:
      "Is particularly beneficial for individuals with ADHD symptoms.",
    scienceDistractionTitle: "Zero Distraction",
    scienceDistractionBody:
      "Standard music is designed to grab your attention with hooks and surprises. Soma's algorithm is engineered for Salience Reduction—it removes these distractions, providing a rich soundscape that fades into the background while keeping your brain engaged.",
    scienceGotIt: "Got it",
  },
  fr: {
    title: "Soma",
    subtitle: "Stimulation cérébrale par la musique.",
    engineName: "Moteur Audio Soma",
    engineType: "Synthèse WebAssembly",
    currentlySelected: "Sélection actuelle",
    waveType: "TYPE d'ONDE",
    beatFreq: "FRÉQ. DU BATTEMENT",
    engineReady: "● Moteur Prêt",
    initializing: "○ Initialisation...",
    scenesTitle: "Ambiances",
    changeScene: "Changer d'ambiance",
    closeMenu: "Fermer le menu",
    loadingScenes: "Chargement des ambiances...",
    craftedWithLove: "Créé avec amour ❤️ par",
    installApp: "Installer l'application Soma26",
    privacy: "Politique de confidentialité",
    theScience: "La Science",
    scienceTitle: "La Science de Soma",
    scienceIntroTitle: "Ce n'est pas magique, c'est de la physique",
    scienceIntroBody:
      "Soma utilise l'entraînement neuronal. Tout comme votre rythme cardiaque s'accélère lorsque vous courez, vos ondes cérébrales se synchronisent naturellement avec des rythmes externes.",
    scienceAmTitle: "Modulation d'amplitude (AM)",
    scienceAmBody:
      "Contrairement aux simples « battements binauraux », Soma utilise des pulsations de volume précises. Pour la concentration, nous modulons le son à 16 Hz. Cela crée un signal clair sur lequel le cortex auditif de votre cerveau peut se caler beaucoup plus efficacement.",
    scienceResearchTitle: "Prouvé par la recherche",
    scienceResearchBody:
      "Une étude de 2024 publiée dans Nature Communications Biology (financée par la National Science Foundation) a utilisé l'IRM et l'EEG pour prouver que ce type spécifique de musique modulée :",
    scienceResearchPoint1:
      "Augmente l'activité dans les réseaux cérébraux liés à l'attention.",
    scienceResearchPoint2:
      "Synchronise efficacement les ondes cérébrales (verrouillage de phase).",
    scienceResearchPoint3:
      "Est particulièrement bénéfique pour les personnes présentant des symptômes de TDAH.",
    scienceDistractionTitle: "Zéro distraction",
    scienceDistractionBody:
      "La musique standard est conçue pour attirer votre attention. L'algorithme de Soma est conçu pour la réduction de la saillance : il élimine ces distractions, offrant un paysage sonore riche qui s'efface en arrière-plan tout en maintenant votre cerveau engagé.",
    scienceGotIt: "Compris",
  },
};

export type TranslationKeys = keyof typeof translations.en;
