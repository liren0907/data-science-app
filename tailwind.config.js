/** @type {import('tailwindcss').Config} */
export default {
  darkMode: 'class',
  content: ['./src/**/*.{html,js,svelte,ts}'],
  theme: {
    extend: {},
  },
  plugins: [
    require('daisyui'),
  ],
  daisyui: {
    themes: [
      {
        industrial: {
          "primary": "#EAB308", // Science Yellow
          "secondary": "#3B82F6", // Logic Blue
          "accent": "#F97316", // Alert Orange
          "neutral": "#0F172A", // Deep Slate
          "base-100": "#ffffff",
          "base-200": "#F8FAFC", // Light Grey
          "base-300": "#F1F5F9", // Border Grey
          "info": "#3B82F6",
          "success": "#22C55E",
          "warning": "#EAB308",
          "error": "#EF4444",
          "--rounded-btn": "0.375rem", // Sharp edges (MD)
          "--rounded-box": "0.5rem",   // Sharp edges (LG)
          "--tab-radius": "0px",       // Pure flat
        },
      },
      "light",
    ],
  },
}

