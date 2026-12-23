<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Widgets\Widget;
use PHPUnit\Framework\Assert;

/** @internal */
trait AssertsWidgets
{
    /** @param class-string<Widget<*>> $widget */
    public function assertWidgetVisible(string $widget): self
    {
        $name = self::nameOf($widget);
        Assert::assertContains($name, $this->widgetNames(), "{$this->describe()} should show the widget [{$name}].");

        return $this;
    }

    /**
     * The page names no such widget to the user, and sends nothing of it.
     *
     * @param  class-string<Widget<*>>  $widget
     */
    public function assertWidgetHidden(string $widget): self
    {
        $name = self::nameOf($widget);
        Assert::assertNotContains($name, $this->widgetNames(), "{$this->describe()} should hide the widget [{$name}].");
        Assert::assertObjectNotHasProperty("widget:{$name}", $this->props);

        return $this;
    }

    /** @return list<mixed> */
    private function widgetNames(): array
    {
        $names = [];
        foreach (['dashboard.widgets', 'headerWidgets', 'footerWidgets'] as $place) {
            array_push($names, ...array_column((array) $this->prop($place), 'name'));
        }

        return $names;
    }

    /**
     * @internal
     *
     * @param  class-string<Widget<*>>  $widget
     */
    public static function nameOf(string $widget): string
    {
        /** @var Widget<*> $built */
        $built = app($widget);

        return $built->name();
    }
}
