<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Http\Catalog;
use Halogen\Notification;
use Halogen\Schema\Status;
use Symfony\Component\HttpFoundation\Response;

/** What a run leads to: its toast, and the page that it goes to, or back to its own. */
final class ActionResult
{
    public private(set) ?string $redirect = null;

    public private(set) bool $isExternal = false;

    public private(set) bool $opensInNewTab = false;

    public private(set) mixed $data = null;

    /** @var class-string<Action<*, *>>|null */
    public private(set) ?string $undo = null;

    private function __construct(
        public readonly ?Notification $notification = null,
        public readonly ?Response $download = null,
        public readonly bool $isPartial = false,
        public readonly ?RevealedValues $revealed = null,
    ) {}

    public static function success(string $title): self
    {
        return new self(Notification::make($title)->status(Status::Success));
    }

    public static function danger(string $title): self
    {
        return new self(Notification::make($title)->status(Status::Danger));
    }

    public static function notify(Notification $notification): self
    {
        return new self($notification);
    }

    /** No toast of the action's own. */
    public static function none(): self
    {
        return new self;
    }

    /** A file, such as `response()->streamDownload(...)`, from an action whose definition has `downloads()` or `openable()`. */
    public static function download(Response $response): self
    {
        return new self(download: $response);
    }

    /**
     * Values that the page shows once, such as a key that the run just made, in a dialog with a button that copies each,
     * from an action whose definition has `reveals()`. The page's answer alone has them: they go in no toast, notification,
     * activity log or event, and a program can't run the action.
     */
    public static function reveal(RevealedValues $values): self
    {
        return new self(revealed: $values);
    }

    /**
     * A run whose first steps are done though a later one failed. The toast is a warning that lists both.
     *
     * @param  list<Step>  $completed
     * @param  list<Step>  $incomplete
     */
    public static function partial(array $completed, array $incomplete): self
    {
        $catalog = Catalog::current();
        $list = fn (Step ...$steps): string => implode(', ', array_map(fn (Step $step): string => $step->reason === null
            ? $step->label
            : $catalog->message('actions.partial.step_because', ['label' => $step->label, 'reason' => $step->reason]), $steps));

        return new self(
            Notification::make($catalog->message('actions.partial.title'))->status(Status::Warning)->body(implode(' ', [
                ...($completed === [] ? [] : [$catalog->message('actions.partial.completed', ['steps' => $list(...$completed)])]),
                ...($incomplete === [] ? [] : [$catalog->message('actions.partial.incomplete', ['steps' => $list(...$incomplete)])]),
            ])),
            isPartial: true,
        );
    }

    /** Goes to a page of the panel or of the application that speaks Inertia. */
    public function redirect(string $url): self
    {
        $this->redirect = $url;
        $this->isExternal = false;

        return $this;
    }

    /** Goes to a page of another site, with a full load. */
    public function redirectExternal(string $url): self
    {
        $this->redirect = $url;
        $this->isExternal = true;

        return $this;
    }

    /** Opens the page that `redirect()` or `redirectExternal()` names in a new tab. */
    public function openInNewTab(): self
    {
        $this->opensInNewTab = true;

        return $this;
    }

    /**
     * Offers in the toast another record action of the resource, which takes this one back: `Publish` with `Unpublish`. The
     * toast has it where the user may run it, and it takes no input.
     *
     * @param  class-string<Action<*, *>>  $action
     */
    public function undo(string $action): self
    {
        $this->undo = $action;

        return $this;
    }

    /** What a program that runs the action reads. The panel's page doesn't show it. */
    public function data(mixed $value): self
    {
        $this->data = $value;

        return $this;
    }
}
