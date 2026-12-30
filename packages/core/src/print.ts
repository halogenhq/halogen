let printing = false;

// Whether the page is on its way to the paper, which is light.
/** @internal */
export function isPrinting(): boolean {
    return printing;
}

// Prepares the page for the paper and brings it back after. A browser prints what it finds: a transition where it stands
// and a chart that a script drew in the size that it has on the screen.
/** @internal */
export function watchPrint(applyAppearance: () => void): void {
    let charts: SVGElement[] = [];
    window.addEventListener('beforeprint', () => {
        printing = true;
        applyAppearance();
        for (const animation of document.getAnimations()) if (animation instanceof CSSTransition) animation.finish();
        charts = [...document.querySelectorAll<SVGElement>("[data-slot='chart'] svg:not([viewBox])")];
        const sizes = charts.map((chart) => `0 0 ${chart.clientWidth} ${chart.clientHeight}`);
        charts.forEach((chart, index) => chart.setAttribute('viewBox', sizes[index]!));
    });
    window.addEventListener('afterprint', () => {
        printing = false;
        applyAppearance();
        charts.forEach((chart) => chart.removeAttribute('viewBox'));
    });
}
