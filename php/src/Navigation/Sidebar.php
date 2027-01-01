<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Halogen\Schema\Absent;
use Halogen\Schema\ScreenSize;
use Halogen\Schema\Sidebar as Schema;
use Halogen\Schema\SidebarCollapsible;
use InvalidArgumentException;

/** The panel's sidebar, which collapses to its icons unless this says otherwise. */
final class Sidebar
{
    private ?SidebarCollapsible $collapsible = null;

    private ?ScreenSize $breakpoint = null;

    private ?string $width = null;

    private ?string $collapsedWidth = null;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** Collapses the sidebar out of the page. */
    public function fullyCollapsible(): self
    {
        $this->collapsible = SidebarCollapsible::Offcanvas;

        return $this;
    }

    /** Keeps the sidebar open on a wide screen. */
    public function withoutCollapsing(): self
    {
        $this->collapsible = SidebarCollapsible::None;

        return $this;
    }

    /** A CSS length, such as `18rem`. */
    public function width(string $width): self
    {
        $this->width = self::length($width);

        return $this;
    }

    /** The width of the icons alone, as a CSS length such as `4rem`. */
    public function collapsedWidth(string $width): self
    {
        $this->collapsedWidth = self::length($width);

        return $this;
    }

    /** On a narrower screen, the sidebar opens over the page. */
    public function breakpoint(ScreenSize $breakpoint): self
    {
        $this->breakpoint = $breakpoint;

        return $this;
    }

    /** @internal */
    public function toSchema(?bool $isCollapsed): Schema
    {
        return new Schema(
            breakpoint: $this->breakpoint ?? Absent::Property,
            collapsedWidth: $this->collapsedWidth ?? Absent::Property,
            collapsible: $this->collapsible ?? Absent::Property,
            isCollapsed: $this->collapsible === SidebarCollapsible::None ? Absent::Property : $isCollapsed ?? Absent::Property,
            width: $this->width ?? Absent::Property,
        );
    }

    private static function length(string $width): string
    {
        return trim($width) !== '' && strpbrk($width, ';{}<>') === false
            ? $width
            : throw new InvalidArgumentException("The sidebar's width [{$width}] isn't a CSS length, such as `18rem`.");
    }
}
