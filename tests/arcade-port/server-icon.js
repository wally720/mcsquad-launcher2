const seal = new URL("./assets/images/SealCircle.png", import.meta.url).href;

export function setServerIcon(image, icon) {
  const source = icon || seal;
  if (image.src === source) return;
  image.referrerPolicy = "no-referrer";
  image.onerror = icon ? () => setServerIcon(image, null) : null;
  image.src = source;
}
