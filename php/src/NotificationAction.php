<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Http\SafeUrl;
use Halogen\Schema\Absent;
use Halogen\Schema\Action;
use Halogen\Schema\ActionView;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Support\Name;
use InvalidArgumentException;

/** A button of a notification. */
final class NotificationAction
{
    private ?string $url = null;

    private ?string $runUrl = null;

    private bool $opensInNewTab = false;

    private bool $marksAsRead = false;

    private bool $marksAsUnread = false;

    private bool $closes = false;

    private Icon|CustomIcon|null $icon = null;

    private Color|CustomColor|null $color = null;

    private ?ActionView $view = null;

    private string|Closure|null $tooltip = null;

    private function __construct(private readonly string|Closure $label) {}

    /** @param string|Closure(): string $label */
    public static function make(string|Closure $label): self
    {
        return new self($label);
    }

    public function url(string $url): self
    {
        $this->url = SafeUrl::check($url);

        return $this;
    }

    /**
     * Runs an action of a record, whose URL `PostResource::runUrl($post, Publish::class)` gives. The panel asks the
     * action's own authorization as the user presses the button.
     */
    public function runUrl(string $url): self
    {
        $this->runUrl = SafeUrl::isWeb($url) ? $url : throw new InvalidArgumentException("[{$url}] is no URL to run: give a relative one, or one of http or https.");

        return $this;
    }

    public function openUrlInNewTab(): self
    {
        $this->opensInNewTab = true;

        return $this;
    }

    public function markAsRead(): self
    {
        $this->marksAsRead = true;

        return $this;
    }

    public function markAsUnread(): self
    {
        $this->marksAsUnread = true;

        return $this;
    }

    /** Closes the toast, or the list of the bell. */
    public function close(): self
    {
        $this->closes = true;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    public function button(): self
    {
        $this->view = ActionView::Button;

        return $this;
    }

    public function link(): self
    {
        $this->view = ActionView::Link;

        return $this;
    }

    /** Shows the icon alone. The label is its accessible name. */
    public function iconButton(): self
    {
        $this->view = ActionView::IconButton;

        return $this;
    }

    /** @param string|Closure(): string $tooltip */
    public function tooltip(string|Closure $tooltip): self
    {
        $this->tooltip = $tooltip;

        return $this;
    }

    /** @internal */
    public function toSchema(): Action
    {
        /** @var string $label */
        $label = value($this->label);
        /** @var string|null $tooltip */
        $tooltip = value($this->tooltip);

        return new Action(
            $label,
            (new Name($label))->id(),
            requiresConfirmation: false,
            close: $this->closes ?: Absent::Property,
            color: $this->color ?? Absent::Property,
            icon: $this->icon ?? Absent::Property,
            markAsRead: $this->marksAsRead ?: Absent::Property,
            markAsUnread: $this->marksAsUnread ?: Absent::Property,
            openUrlInNewTab: $this->opensInNewTab ?: Absent::Property,
            runUrl: $this->runUrl ?? Absent::Property,
            tooltip: $tooltip ?? Absent::Property,
            url: $this->url ?? Absent::Property,
            view: $this->view ?? Absent::Property,
        );
    }
}
