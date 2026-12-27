<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Closure;
use Halogen\DashboardLayouts\PlacedWidget;
use Halogen\Http\DashboardLayouts;
use Halogen\Http\PageResource;
use Halogen\PanelResources;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Translation\PotentiallyTranslatedString;
use Illuminate\Validation\Rule;
use LogicException;

/** @internal */
final readonly class DashboardLayoutController
{
    private const int MOST = 200;

    private PageResource $dashboard;

    public function __construct(private DashboardLayouts $layouts, private PanelResources $resources, #[RouteParameter('resource')] string $resource)
    {
        $found = $resources->get($resource);
        $this->dashboard = $found instanceof PageResource ? $found : throw new LogicException("{$resource} is no page.");
    }

    public function update(Request $request): RedirectResponse
    {
        /** @var array{widgets: list<array{name: string, columnSpan?: int|string|null}>, hidden: list<string>} $sent */
        $sent = $request->validate([
            'widgets' => ['present', 'list', 'max:'.self::MOST],
            'widgets.*.name' => ['required', 'string', 'distinct:strict'],
            'widgets.*.columnSpan' => ['nullable', function (string $attribute, mixed $value, Closure $fail): void {
                /** @var Closure(string): PotentiallyTranslatedString $fail */
                if (PlacedWidget::width($value) === null) {
                    $fail('validation.in')->translate();
                }
            }],
            'hidden' => ['present', 'list', 'max:'.self::MOST],
            'hidden.*' => ['required', 'string', 'distinct:strict', Rule::notIn(array_filter($request->collect('widgets')->pluck('name')->all(), is_string(...)))],
        ]);
        $this->layouts->write($this->dashboard, [
            ...array_map(fn (array $widget): PlacedWidget => new PlacedWidget($widget['name'], $widget['columnSpan'] ?? null), $sent['widgets']),
            ...array_map(fn (string $name): PlacedWidget => new PlacedWidget($name, isHidden: true), $sent['hidden']),
        ]);

        return $this->back();
    }

    public function destroy(): RedirectResponse
    {
        $this->layouts->delete($this->dashboard);

        return $this->back();
    }

    private function back(): RedirectResponse
    {
        return redirect()->back(fallback: $this->resources->url($this->dashboard, 'index'));
    }
}
