// Scroll-linked hero parallax only. Native scrolling, no scroll hijacking: every scene stays readable
// at the scroll position you land on.
function load(file) {
  const script = document.createElement('script');
  script.src = new URL('vendor/' + file, import.meta.url);
  return new Promise((resolve, reject) => {
    script.onload = resolve;
    script.onerror = reject;
    document.head.append(script);
  });
}

let loading;
let motionContext;

export async function startMotion(query) {
  loading ??= load('gsap.min.js').then(() => load('ScrollTrigger.min.js'));
  await loading;
  if (!query.matches || motionContext) return;

  const { gsap, ScrollTrigger } = window;
  gsap.registerPlugin(ScrollTrigger);
  document.documentElement.classList.add('motion');

  motionContext = gsap.context(() => {
    const hero = { trigger: '.hero', start: 'top top', end: 'bottom top', scrub: true };
    gsap.to('.hero-ring', { '--cable': 1.3, yPercent: 6, ease: 'none', scrollTrigger: hero });
    gsap.to('#hero-shot', { yPercent: -5, ease: 'none', scrollTrigger: hero });
  });
  ScrollTrigger.refresh();

  const cleanup = () => {
    if (query.matches) return;
    query.removeEventListener('change', cleanup);
    motionContext.revert();
    motionContext = undefined;
    document.documentElement.classList.remove('motion');
  };
  query.addEventListener('change', cleanup);
}
