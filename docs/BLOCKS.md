Architecture du Moteur Neuro-Acoustique (Rust + FundSP)
Ce document décrit l'architecture d'un générateur de musique fonctionnelle conçu pour la concentration (Focus) et la relaxation. L'objectif est d'implémenter un graphe audio en Rust utilisant la bibliothèque fundsp, en respectant les principes de la modulation d'amplitude ciblée et de la réduction de saillance.
Vue d'ensemble du Pipeline DSP
Le signal audio doit traverser quatre blocs distincts :
1. Source Generation (Carrier): Synthèse de textures sonores à faible saillance.
2. Spectral Splitter: Division du signal en bandes de fréquences.
3. Neuro-Modulator (Core): Application de la modulation d'amplitude (AM) sur une bande précise.
4. Spatializer & Mixer: Recombinaison et placement 3D.

--------------------------------------------------------------------------------
Block 1: Le "Carrier" (Générateur de Source)
Objectif : Créer un fond sonore riche mais non distrayant. Selon les principes de Salience Reduction (réduction de la saillance), le son ne doit pas contenir de transitoires brusques (attaques rapides) ni de fréquences vocales agressives qui déclenchent l'attention involontaire.
Spécifications pour fundsp :
• Couche de Bruit (Masking) : Utiliser du Bruit Rose (pink_noise) ou Brun. Le bruit rose a une densité spectrale en 1/f qui imite les environnements naturels et masque les bruits ambiants distrayants.
• Couche Tonale (Pads/Drones) :
    ◦ Utiliser des oscillateurs doux (Sinus, Triangle) ou des tables d'ondes filtrées.
    ◦ Enveloppes ADSR : Temps d'attaque (Attack) très lent (> 500ms) pour éviter les "clics" ou les chocs percussifs.
• Contrainte Harmonique : Limiter la génération de notes à une gamme pentatonique (5 notes). Cela réduit la charge cognitive car le cerveau n'a pas à anticiper de résolutions harmoniques complexes (tension-résolution), contrairement à la musique tonale occidentale classique.

--------------------------------------------------------------------------------
Block 2: Le Modulateur Spectral (Le "Secret Sauce")
Objectif : C'est le cœur du système. Contrairement aux battements binauraux (qui jouent sur la phase), nous utilisons une Modulation d'Amplitude (AM) directe. L'objectif est de créer un "Neural Phase Locking" (verrouillage de phase neuronal).
Spécifications Critiques :
• Fréquence Cible (LFO) :
    ◦ Pour le mode Focus, le LFO doit osciller strictement à 16 Hz (ou plage 12-20 Hz). C'est la fréquence des ondes Bêta associée à l'attention soutenue et au contrôle cognitif.
    ◦ Pour le mode Sommeil, la cible est les ondes lentes (Slow Oscillations) autour de 0.8 Hz.
• Filtrage Crossover (Crucial) : Ne pas moduler tout le spectre !
    ◦ La modulation à 16 Hz appliquée aux hautes fréquences crée une rugosité (roughness) désagréable.
    ◦ Implémentation : Diviser le signal. Appliquer le LFO d'amplitude (Tremolo) uniquement sur la bande 200 Hz à 1000 Hz (Bas-Médiums).
    ◦ Les basses (< 200 Hz) et les aigus (> 1 kHz) doivent rester "stables" ou être modulés beaucoup plus lentement.

--------------------------------------------------------------------------------
Block 3: La Grille Temporelle (Clock & Sync)
Objectif : Masquer la nature artificielle de la modulation de 16 Hz en l'alignant mathématiquement avec la structure musicale.
Logique Mathématique :
• Fixer le tempo global (BPM) à 120 BPM.
• 120 BPM=2 Hz (2 battements par seconde).
• La modulation de 16 Hz correspond donc exactement à une triple croche (1/32 
e
ˋ
 me
  de note).
• Instruction Code : Le LFO de modulation ne doit pas être un oscillateur libre (free-running), il doit être synchronisé ou réinitialisé sur la grille temporelle pour éviter le déphasage rythmique perceptible.

--------------------------------------------------------------------------------
Block 4: Le Séquenceur Probabiliste ("Small AI")
Objectif : Remplacer le compositeur humain pour éviter la lassitude auditive causée par les boucles courtes.
Logique de l'Agent :
• Ne pas utiliser de réseaux de neurones complexes pour la génération audio brute. Utiliser une machine à états ou des chaînes de Markov pour l'arrangement.
• Structure Macro :
    ◦ Warm-up (0-5 min) : Intensité de modulation faible, densité musicale faible.
    ◦ Deep Work (5-20 min) : Modulation 16 Hz à profondeur maximale, volume stable.
• Sélection des Blocs : L'algorithme choisit aléatoirement des accords ou des textures dans la banque pentatonique, mais applique des règles strictes pour rejeter toute combinaison créant une dissonance forte ou une dynamique soudaine (Salience Checker).

--------------------------------------------------------------------------------
Block 5: Spatialisation & Sortie
Objectif : "Externaliser" le son pour qu'il semble venir de l'environnement et non de l'intérieur de la tête (fatigue des écouteurs).
Spécifications :
• Utiliser des délais inter-auraux (ITD) légers ou des filtres simulant une HRTF (Head-Related Transfer Function) générique.
• Le bruit de fond (Pink Noise) doit être stéréo et large pour envelopper l'utilisateur, tandis que la modulation à 16 Hz doit être centrée ou légèrement spatialisée pour garantir l'efficacité de l'entraînement.