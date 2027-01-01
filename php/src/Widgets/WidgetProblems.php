<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Page as HeaderPage;
use Halogen\DeclarationCheck;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

/**
 * The widgets of a page.
 *
 * @internal
 */
final readonly class WidgetProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function widgetsOf(Resource $resource): void
    {
        $at = DeclarationCheck::at($resource);
        try {
            $widgets = WidgetProps::placed([...$resource->headerWidgets(), ...$resource->footerWidgets()]);
        } catch (InvalidArgumentException $error) {
            $this->check->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        $this->widgets($at, $widgets, $resource->model());
        $this->shownByDefault($at, $widgets, 'a dashboard');
    }

    /**
     * @param  list<Placement<*>>  $widgets
     * @param  class-string<Model>|null  $model  Whose policy decides where a widget names none.
     */
    public function widgets(string $at, array $widgets, ?string $model, bool $isOfRecord = false): void
    {
        $placed = [];
        foreach ($widgets as $widget) {
            $name = $widget->widget()->name();
            $onIt = "{$at}: ".class_basename($widget->widget);
            if (preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $name) !== 1) {
                $this->check->problems[] = "{$onIt} has the name [{$name}], which isn't in kebab case.";
            }
            foreach ($widget->pages as $page) {
                if (isset($placed[$name][$page->name])) {
                    $this->check->problems[] = "{$onIt} and ".class_basename($placed[$name][$page->name])." are both [{$name}] on one page, which keeps their state by it. Drop one, or give it a `name()` of its own.";
                    break;
                }
                $placed[$name][$page->name] = $widget->widget;
            }
            foreach ($widget->models as $followed) {
                $lists = array_filter($this->check->declared, fn (Resource $resource): bool => $resource->model() === $followed);
                if ($lists === []) {
                    $this->check->problems[] = "{$onIt} is live() with {$followed}, whose records no resource of the panel lists.";
                } elseif (array_all($lists, fn (Resource $resource): bool => $resource->parentResource() !== null)) {
                    $this->check->problems[] = "{$onIt} is live() with {$followed}, whose lists are each under a parent record and told of apart. Leave it out.";
                }
            }
            $shown = $widget->widget();
            $nested = $shown instanceof ResourceWidget ? $this->check->declared[$shown->resource()] ?? null : null;
            if ($nested?->parentResource() !== null) {
                $this->check->problems[] = "{$onIt} shows the table of ".$nested::class.', whose records have their pages under a parent record. Show another resource\'s.';
            }
            if ($shown instanceof CalendarWidget && $nested !== null && $nested->resolveTable()->calendar === null) {
                $this->check->problems[] = "{$onIt} shows the calendar of ".$nested::class.', whose table has none. Give it one with `calendar()`.';
            }
            if ($shown instanceof PlannerWidget && $nested !== null && $nested->resolveTable()->planner === null) {
                $this->check->problems[] = "{$onIt} shows the planner of ".$nested::class.', whose table has none. Give it one with `planner()`.';
            }
            if ($widget->ability !== null) {
                $this->check->abilities->ability($onIt, $widget->abilityModel ?? $model, $widget->ability, takesRecord: $widget->abilityModel === null && $model !== null && ($isOfRecord || ! in_array(HeaderPage::Index, $widget->pages, true)));
            }
        }
    }

    /** @param list<Placement<*>> $widgets */
    public function shownByDefault(string $at, array $widgets, string $where): void
    {
        foreach ($widgets as $widget) {
            if ($widget->isHiddenByDefault) {
                $this->check->problems[] = "{$at}: ".class_basename($widget->widget)." is hiddenByDefault(), and nobody can add it here. Leave that to {$where}.";
            }
        }
    }

    /** @param list<Placement<*>> $widgets */
    public function placedAnywhere(string $at, array $widgets): void
    {
        foreach ($widgets as $widget) {
            if ($widget->pages !== Placement::ALL) {
                $this->check->problems[] = "{$at}: ".class_basename($widget->widget).' is placed with on(), which is for the pages of a resource.';
            }
        }
    }
}
