<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Http\SafeUrl;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\WidgetEmptyState;
use Halogen\Schema\WidgetLink;

/** What a chart or an overview without figures shows. */
final class EmptyState
{
    private ?string $description = null;

    private Icon|CustomIcon|null $icon = null;

    private ?WidgetLink $action = null;

    private function __construct(private readonly string $heading) {}

    public static function make(string $heading): self
    {
        return new self($heading);
    }

    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /** @param string|ListUrl<*> $url Where the figures come from. */
    public function action(string $label, string|ListUrl $url): self
    {
        $this->action = new WidgetLink($label, SafeUrl::check((string) $url));

        return $this;
    }

    /** @internal */
    public function toSchema(): WidgetEmptyState
    {
        return new WidgetEmptyState($this->heading, $this->action ?? Absent::Property, $this->description ?? Absent::Property, $this->icon ?? Absent::Property);
    }
}
