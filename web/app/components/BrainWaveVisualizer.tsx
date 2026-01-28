'use client';

import { useEffect, useRef } from 'react';

export default function BrainWaveVisualizer({ isPlaying }: { isPlaying: boolean }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    let animationFrameId: number;
    let offset = 0;

    const draw = () => {
      const { width, height } = canvas;
      ctx.clearRect(0, 0, width, height);

      // Only draw if playing or in transition (though CSS handles opacity)
      const waveCount = 3;
      const baseFrequency = 0.02;
      const baseAmplitude = 20;
      const speed = 0.05;

      for (let i = 0; i < waveCount; i++) {
        ctx.beginPath();
        ctx.lineWidth = 2;
        
        const alpha = 0.1 + (i * 0.1);
        ctx.strokeStyle = `rgba(99, 102, 241, ${alpha})`;

        for (let x = 0; x <= width; x += 1) {
          const freq = baseFrequency * (1 + i * 0.5);
          const amp = baseAmplitude * (1 - i * 0.2);
          
          const y = height / 2 + 
                    Math.sin(x * freq + offset + i) * amp + 
                    Math.sin(x * freq * 0.5 - offset * 0.5) * (amp * 0.5);

          if (x === 0) {
            ctx.moveTo(x, y);
          } else {
            ctx.lineTo(x, y);
          }
        }
        ctx.stroke();
      }

      offset += speed;
      animationFrameId = requestAnimationFrame(draw);
    };

    canvas.width = 200;
    canvas.height = 100;

    draw();

    return () => {
      cancelAnimationFrame(animationFrameId);
    };
  }, []); // Only run once, animation state is purely time-based

    return (

      <div className={`w-full flex justify-center py-2 transition-opacity duration-1000 ${isPlaying ? "opacity-100" : "opacity-0"}`}>

        <canvas 

          ref={canvasRef} 

          className="w-full max-w-[200px] h-[80px]"

        />

      </div>

    );

  }

  