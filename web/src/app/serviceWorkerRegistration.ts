export function registerServiceWorker(scriptUrl: string) {
  if (!("serviceWorker" in navigator)) return;
  const container = navigator.serviceWorker;
  const replacingAnEarlierVersion = container.controller !== null;

  let reloading = false;
  container.addEventListener("controllerchange", () => {
    if (!replacingAnEarlierVersion || reloading) return;
    reloading = true;
    location.reload();
  });

  container
    .register(scriptUrl)
    .then((registration) => registration.update())
    .catch((error: unknown) => {
      console.warn("Service Worker を登録できませんでした", error);
    });
}
