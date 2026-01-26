
--------------------------------------------------------------------------------
Concept: The "Neuro-Acoustic Entrainment Engine"
Tell your agent that the goal is not just to generate "ambient music," but to build a Functional Audio Graph composed of three distinct functional layers: the Carrier, the Modulator, and the Spatializer.
1. The Carrier Layer (Low-Salience Sound Source)
This layer generates the raw audio. According to Brain.fm's white paper and research, the goal here is Salience Reduction—creating sound that does not trigger the brain's "alert" systems.
• Instruction for Agent: "Create a sound source designed for 'background persistence' rather than active listening."
• Spectral Content: Use Pink Noise or Brown Noise as a base to fill the frequency spectrum and mask environmental distractions.
• Tonal Content: Use synthesized "Pads" or "Drones." Implement smooth ADSR envelopes (slow attack, long release) to avoid sudden transients (sharp sounds), which distract the brain.
• Harmony: Limit the musical notes to a Pentatonic Scale. This reduces "cognitive load" because the brain doesn't have to process complex harmonic resolutions (a technique used by Endel).
2. The Modulation Layer (The "Active Ingredient")
This is the core scientific differentiator. Unlike "binaural beats" (which rely on phantom difference tones), this engine must use Amplitude Modulation (AM) applied directly to the stereo channels to trigger Neural Phase Locking.
• Instruction for Agent: "Implement a precise Amplitude Modulation (Tremolo) effect, but apply it selectively using a crossover filter."
• The Frequency Filter (Crucial): Do not modulate the whole signal. Instruct the agent to split the audio and apply the modulation only to the Low-Mid frequencies (specifically 200 Hz to 1 kHz).
    ◦ Why? Modulating high frequencies (>1kHz) creates "roughness" and is annoying/distracting. Modulating only the mids allows for strong neural entrainment without fatiguing the ear.
• The Target Rate (LFO): Set the modulation rate to 16 Hz (Beta waves) for the "Focus" mode.
    ◦ Note: If implementing a Sleep mode, the target is 0.8 Hz (Slow/Delta waves) to induce deep sleep oscillations.
3. The Temporal Grid (BPM Synchronization)
To make the artificial modulation feel "musical" rather than like a helicopter noise, it must align with the musical tempo.
• Instruction for Agent: "Synchronize the modulation LFO with the global BPM."
• The Math: Set the tempo to 120 BPM (which is 2 Hz).
    ◦ 16 Hz is exactly a 1/32 note (triple croche) at this tempo.
    ◦ This aligns the neural stimulation with the musical grid, making it effective for entrainment while remaining aesthetically pleasing.
4. The Spatializer (3D Immersion)
Brain.fm uses spatial audio to make the sound appear to come from the room, not "inside the head."
• Instruction for Agent: "Apply a mock-HRTF (Head-Related Transfer Function) or 3D spatialization effect."
• Implementation: Use slight delays and filter differences between the left and right channels to "externalize" the sound.