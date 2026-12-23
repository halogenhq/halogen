<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Schema\Absent;
use Halogen\Schema\Action;
use Halogen\Schema\Notification as Toast;
use Halogen\Schema\Status;
use Inertia\Inertia;

/** A toast on the next page that the user sees. */
final class Notification
{
    private Status $status = Status::Info;

    private ?string $body = null;

    private bool $isPersistent = false;

    /** @var list<Action> */
    private array $actions = [];

    private function __construct(private readonly string $title) {}

    public static function make(string $title): self
    {
        return new self($title);
    }

    public function status(Status $status): self
    {
        $this->status = $status;

        return $this;
    }

    public function body(string $body): self
    {
        $this->body = $body;

        return $this;
    }

    /** Stays until the user closes it. */
    public function persistent(): self
    {
        $this->isPersistent = true;

        return $this;
    }

    /** @internal */
    public function action(Action $action): self
    {
        $this->actions[] = $action;

        return $this;
    }

    /** @internal */
    public function toSchema(): Toast
    {
        return new Toast($this->status, $this->title, actions: $this->actions === [] ? Absent::Property : $this->actions, body: $this->body ?? Absent::Property, duration: $this->isPersistent ? 'persistent' : Absent::Property);
    }

    public function send(): void
    {
        $toasts = Inertia::getFlashed()['toasts'] ?? [];
        // As an array, since a session keeps JSON.
        Inertia::flash('toasts', [...(is_array($toasts) ? $toasts : []), (array) json_decode((string) json_encode($this->toSchema(), JSON_THROW_ON_ERROR), true)]);
    }
}
