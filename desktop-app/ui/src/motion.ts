// j'anime l'arrivée et le départ d'une ligne : elle s'ouvre ou se replie, et
// les autres lignes glissent au lieu de sauter. Une sortie est plus rapide
// qu'une entrée, et rien ne bouge si le système demande moins d'animations.
const EASE = "cubic-bezier(.2, .8, .2, 1)";
const BOX = [
  "height",
  "minHeight",
  "paddingTop",
  "paddingBottom",
  "borderTopWidth",
  "borderBottomWidth",
] as const;

function calm(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function frames(el: Element): [Keyframe, Keyframe] {
  const style = getComputedStyle(el);
  const gap = el.parentElement
    ? parseFloat(getComputedStyle(el.parentElement).rowGap) || 0
    : 0;
  const open: Keyframe = { overflow: "hidden", opacity: 1, marginBottom: "0px" };
  const shut: Keyframe = { overflow: "hidden", opacity: 0, marginBottom: `${-gap}px` };
  for (const k of BOX) {
    open[k] = style[k];
    shut[k] = "0px";
  }
  return [shut, open];
}

export function rowEnter(el: Element, done: () => void) {
  if (calm()) return done();
  el.animate(frames(el), { duration: 260, easing: EASE });
  setTimeout(done, 260);
}

export function rowLeave(el: Element, done: () => void) {
  if (calm()) return done();
  el.animate(frames(el).reverse(), { duration: 200, easing: "ease-in", fill: "forwards" });
  // une minuterie plutôt que `finished`, qui peut rester suspendu quand la
  // fenêtre est cachée
  setTimeout(done, 200);
}
