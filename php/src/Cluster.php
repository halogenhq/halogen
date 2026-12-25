<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Attributes\ClassAttributes;
use Halogen\Attributes\Slug;
use Halogen\I18n\Words;
use Halogen\Navigation\ShowsInNavigation;
use Halogen\Support\Name;
use Illuminate\Support\Str;

/**
 * Gathers resources and pages under one item of the sidebar, which leads to the first of them that the user may open. Each
 * names it with `cluster()`.
 */
abstract class Cluster
{
    use ShowsInNavigation;

    /**
     * The cluster of a class, such as the one that an application named to a plugin.
     *
     * @param  class-string<self>  $class
     */
    final public static function of(string $class): self
    {
        /** @var self */
        return app($class);
    }

    /** Its place in the panel's URLs, before its members'. */
    public function slug(): string
    {
        return ClassAttributes::of($this, Slug::class)->slug ?? $this->name()->id();
    }

    public function title(): string
    {
        return Words::text($this->name()->title());
    }

    public function navigationLabel(): string
    {
        return $this->title();
    }

    /** What its members' breadcrumbs start with. */
    public function breadcrumb(): string
    {
        return $this->title();
    }

    private function name(): Name
    {
        return new Name(Str::chopEnd(class_basename(static::class), 'Cluster'));
    }
}
