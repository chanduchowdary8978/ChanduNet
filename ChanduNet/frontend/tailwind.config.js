/** Theme colours are CSS variables so dark and light share one set of classes. */
const v = (name) => `rgb(var(--${name}) / <alpha-value>)`;
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: { bg: v("bg"), panel: v("panel"), line: v("line"), ink: v("ink"), muted: v("muted"), accent: v("accent") },
    },
  },
};
