/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        void: "#05070a",
        panel: "#0a1016",
        panel2: "#0d1620",
        line: "#1a3342",
        cyan: "#21d4fd",
        teal: "#19f2b4",
        amber: "#ffc857",
        danger: "#ff4d6d"
      },
      fontFamily: {
        mono: ["JetBrains Mono", "SFMono-Regular", "Menlo", "monospace"],
        sans: ["Inter", "ui-sans-serif", "system-ui"]
      },
      boxShadow: {
        glow: "0 0 24px rgba(33, 212, 253, 0.22)",
        insetline: "inset 0 0 0 1px rgba(33, 212, 253, 0.14)"
      }
    }
  },
  plugins: []
};
