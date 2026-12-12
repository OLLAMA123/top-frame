function load(file) {
  const script = document.createElement('script');
  script.src = new URL('vendor/' + file, import.meta.url);
  return new Promise((resolve, reject) => {
    script.onload = resolve;
    script.onerror = reject;
    document.head.append(script);
  });
}

const select = (selector) => document.querySelector(selector);
const clamp = (value, min, max) => Math.min(max, Math.max(min, value));
let loading;
let motionContext;

export async function startMotion(query) {
  if (!loading) {
    loading = Promise.all([
      load('gsap.min.js').then(() => load('ScrollTrigger.min.js')),
      load('lenis.min.js'),
    ]);
  }
  await loading;
  if (!query.matches || motionContext) return;

  const { gsap, ScrollTrigger, Lenis } = window;
  gsap.registerPlugin(ScrollTrigger);
  ScrollTrigger.config({ syncInterval: 0 });
  gsap.config({ autoSleep: 30 });

  const root = document.documentElement;
  const ring = select('.hero-ring');
  const stage = select('.assembly-frame');
  const count = select('#layer-count');
  const marks = [...document.querySelectorAll('#layer-marks li')];
  const activeAnchor = document.getElementById(location.hash.slice(1));
  const anchorWasVisible = activeAnchor && Math.abs(activeAnchor.getBoundingClientRect().top) < 20;
  root.classList.add('motion');

  const lenis = new Lenis({ autoRaf: false, smoothWheel: true, lerp: 0.13, syncTouch: false });
  let raf = 0;
  const tick = time => {
    lenis.raf(time);
    raf = lenis.isScrolling === 'smooth' ? requestAnimationFrame(tick) : 0;
  };
  lenis.on('virtual-scroll', ({ event }) => {
    if (!raf && event.type === 'wheel') raf = requestAnimationFrame(tick);
  });
  lenis.on('scroll', ScrollTrigger.update);

  function scene(section, tween) {
    return gsap.timeline({
      defaults: { ease: 'none' },
      scrollTrigger: {
        trigger: section,
        start: 'top top',
        end: 'bottom bottom',
        scrub: 1,
        invalidateOnRefresh: true,
      },
    }).add(tween);
  }

  motionContext = gsap.context(() => {
    gsap.to(ring, {
      '--cable': 1.48,
      yPercent: 10,
      ease: 'none',
      scrollTrigger: { trigger: '.hero', start: 'top top', end: 'bottom top', scrub: true },
    });
    gsap.to('#hero-shot', {
      yPercent: -9,
      ease: 'none',
      scrollTrigger: { trigger: '.hero', start: 'top top', end: 'bottom top', scrub: .6 },
    });

    const rail = select('.feature-rail');
    const strip = select('.strip-sec');
    const track = select('.track-viewport');
    const feature = gsap.timeline()
      .to(rail, { x: () => -Math.max(rail.scrollWidth - innerWidth, 0), duration: 1, ease: 'none' }, 0)
      .to(strip, { x: () => Math.max(track.clientWidth - strip.offsetWidth - 2 * strip.offsetLeft, 0), duration: 1, ease: 'none' }, 0);
    scene('#movement', feature);

    const entrance = gsap.timeline()
      .to('.door-left', { rotateY: -110, ease: 'none', duration: .73 }, .15)
      .to('.door-right', { rotateY: 110, ease: 'none', duration: .73 }, .15)
      .to('.portal-camera', { scale: 3.1, ease: 'power1.in', duration: .78 }, .16)
      .to('.portal-copy', { opacity: 0, y: -22, ease: 'power1.in', duration: .35 }, .37);
    scene('.portal', entrance);

    const cursor = { position: 0 };
    const cover = gsap.quickSetter(stage.lastElementChild, 'scaleY');
    const zoom = gsap.quickSetter(stage.firstElementChild, 'scale');
    const checkpoints = [.86, .52, .4, .22, 0];
    let visible;
    function draw() {
      const progress = clamp(cursor.position, 0, 4);
      const index = Math.min(Math.floor(progress), 3);
      const blend = progress - index;
      cover(gsap.utils.interpolate(checkpoints[index], checkpoints[index + 1], blend));
      zoom(1 + progress * .0125);
      const step = Math.min(5, Math.round(progress) + 1);
      if (step === visible) return;
      visible = step;
      count.textContent = '0' + step + ' / 05';
      marks.forEach((mark, i) => mark.classList.toggle('todo', i >= step));
    }
    draw();
    scene('#assembly', gsap.to(cursor, { position: 4, ease: 'none', onUpdate: draw }));
  });

  ScrollTrigger.refresh();
  if (anchorWasVisible) activeAnchor.scrollIntoView();

  const cleanup = () => {
    if (query.matches) return;
    query.removeEventListener('change', cleanup);
    if (raf) cancelAnimationFrame(raf);
    lenis.destroy();
    motionContext.revert();
    motionContext = undefined;
    stage.lastElementChild.style.removeProperty('transform');
    stage.firstElementChild.style.removeProperty('transform');
    count.textContent = '05 / 05';
    marks.forEach(mark => mark.classList.remove('todo'));
    root.classList.remove('motion');
  };
  query.addEventListener('change', cleanup);
}
