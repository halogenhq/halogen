<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Field;
use Halogen\Form\FormComponent;
use Halogen\Notification;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

/**
 * How an action shows, what its modal collects and which records offer it.
 *
 * @template TModel of Model|Input
 * @template TInput of Input
 */
final class Definition extends Modal
{
    public private(set) ?string $name = null;

    /** @internal */
    public private(set) ?string $pastLabel = null;

    public private(set) bool $isConfirmed = false;

    public private(set) bool $isPasswordConfirmed = false;

    public private(set) bool $isDestructive = false;

    /** @var class-string<TInput>|null */
    public private(set) ?string $input = null;

    /** @var (Closure(Columns<TInput>, Columns<TModel>): list<Field|FormComponent>)|null */
    public private(set) ?Closure $schema = null;

    /** @var (Closure(Columns<TInput>): Column<TInput, *>)|null */
    public private(set) ?Closure $selected = null;

    /** @var (Closure(TModel): bool)|null */
    public private(set) ?Closure $visible = null;

    /** @var (Closure(TModel): bool)|null */
    public private(set) ?Closure $disabled = null;

    public private(set) DenialDisplay $denial = DenialDisplay::Hidden;

    public private(set) ?string $denialMessage = null;

    public private(set) bool $isDeselecting = false;

    public private(set) ?Limit $rateLimit = null;

    /** @var (Closure(int): Notification)|null */
    public private(set) ?Closure $rateLimitedNotification = null;

    public private(set) bool $isVersioned = false;

    public private(set) bool $isDownload = false;

    /** @internal */
    public private(set) bool $isOpenable = false;

    public private(set) bool $isRevealing = false;

    public private(set) bool $isUndoable = false;

    public private(set) bool $isAtomic = false;

    /** @internal */
    public private(set) bool $leavesTransactions = false;

    public private(set) bool $isQueued = false;

    public private(set) ?string $queue = null;

    public private(set) ?int $timeout = null;

    /** @internal Whether one run of it goes on at a time. */
    public private(set) bool $isExclusive = false;

    /** @var list<KeyBinding> */
    public private(set) array $keyBindings = [];

    /** @var (Closure(TModel): string)|null */
    public private(set) ?Closure $labelOf = null;

    /** @var (Closure(TModel): (Icon|CustomIcon))|null */
    public private(set) ?Closure $iconOf = null;

    /** @var (Closure(TModel): (Color|CustomColor))|null */
    public private(set) ?Closure $colorOf = null;

    /** @var (Closure(TModel): (string|null))|null */
    public private(set) ?Closure $tooltipOf = null;

    /** @var (Closure(TModel): (NavigationBadge|null))|(Closure(): (NavigationBadge|null))|null */
    public private(set) ?Closure $badgeOf = null;

    /** @var (Closure(TModel): string)|null */
    public private(set) ?Closure $modalHeadingOf = null;

    /** @var (Closure(TModel): string)|null */
    public private(set) ?Closure $modalDescriptionOf = null;

    /** @var (Closure(Columns<TModel>): Infolist)|null */
    public private(set) ?Closure $content = null;

    /** @var (Closure(TModel): TInput)|null */
    public private(set) ?Closure $fill = null;

    /** @var (Closure(Columns<TModel>): RowPatch)|null */
    public private(set) ?Closure $optimistic = null;

    /** @var (Closure(TModel, Columns<TModel>): RowPatch)|null */
    public private(set) ?Closure $optimisticOf = null;

    /** @var list<class-string<Action<*, *>>> */
    public private(set) array $footerActions = [];

    public private(set) ?string $successNotificationTitle = null;

    public private(set) ?string $failureNotificationTitle = null;

    /**
     * Whether nothing here asks for more than an action of a form has.
     *
     * @internal
     */
    public function isOfForm(): bool
    {
        return ! $this->isSlideOver && ! $this->isVersioned && ! $this->isDownload && ! $this->isRevealing && ! $this->isUndoable && ! $this->isQueued && $this->keyBindings === [] && $this->footerActions === [] && $this->optimistic === null
            && array_all([$this->visible, $this->disabled, $this->labelOf, $this->iconOf, $this->colorOf, $this->tooltipOf, $this->badgeOf, $this->modalHeadingOf, $this->modalDescriptionOf, $this->optimisticOf, $this->content], fn (?Closure $asked): bool => $asked === null);
    }

    /** Replaces the wire ID that the class's name gives, as in `publish-now`. */
    public function name(string $name): static
    {
        $this->name = $name;

        return $this;
    }

    /** What the activity log says that a run did, as `Approved` does for an action labelled `Approve`. */
    public function pastLabel(string $label): static
    {
        $this->pastLabel = $label;

        return $this;
    }

    public function requiresConfirmation(): static
    {
        $this->isConfirmed = true;

        return $this;
    }

    /** Asks for the user's password before a run, unless they confirmed it lately, as `passwordConfirmation()` says. */
    public function requiresPasswordConfirmation(): static
    {
        $this->isPasswordConfirmed = true;

        return $this;
    }

    /** Tells a client that runs the action without the panel's pages to ask first. A page asks with `requiresConfirmation()`. */
    public function destructive(): static
    {
        $this->isDestructive = true;

        return $this;
    }

    /**
     * The fields of the modal, which fill the input, and their layouts: `schema(PublishInput::class, fn (Columns $input)
     * => [...])`. A relationship's select names the relation of the record, which the closure takes second.
     *
     * @param  class-string<TInput>  $input
     * @param  Closure(Columns<TInput>, Columns<TModel>): list<Field|FormComponent>  $components
     */
    public function schema(string $input, Closure $components): static
    {
        $this->input = $input;
        $this->schema = $components;

        return $this;
    }

    /**
     * Gives a record's action the route keys of the rows that the user ticked, those that they reach alone:
     * `accessSelectedRecords(CopyInput::class, fn (Columns $input) => $input->posts)`, where the input takes an array.
     *
     * @param  class-string<TInput>  $input
     * @param  Closure(Columns<TInput>): Column<TInput, *>  $parameter
     */
    public function accessSelectedRecords(string $input, Closure $parameter): static
    {
        $this->input = $input;
        $this->selected = $parameter;

        return $this;
    }

    /**
     * What the modal starts from on the record that it opens on, in place of the fields' defaults.
     *
     * @param  Closure(TModel): TInput  $input
     */
    public function fillUsing(Closure $input): static
    {
        $this->fill = $input;

        return $this;
    }

    /** @param Closure(TModel): bool $visible */
    public function visibleUsing(Closure $visible): static
    {
        $this->visible = $visible;

        return $this;
    }

    /** @param Closure(TModel): bool $disabled */
    public function disabledUsing(Closure $disabled): static
    {
        $this->disabled = $disabled;

        return $this;
    }

    /** Shows the action disabled where the policy denies it, with the policy's message as its tooltip, rather than hiding it. */
    public function authorizationTooltip(): static
    {
        $this->denial = DenialDisplay::Tooltip;

        return $this;
    }

    /** Shows the action where the policy denies it, and the policy's message as a toast when the user picks it. */
    public function authorizationNotification(): static
    {
        $this->denial = DenialDisplay::Notification;

        return $this;
    }

    /** What the tooltip or the toast says where the policy gives no message. */
    public function authorizationMessage(string $message): static
    {
        $this->denialMessage = $message;

        return $this;
    }

    /** Clears the table's selection once a bulk action has run. */
    public function deselectRecordsAfterCompletion(): static
    {
        $this->isDeselecting = true;

        return $this;
    }

    /** How often one user may run the action, on one record for a record's action. Its `by()` is left out. */
    public function rateLimit(Limit $limit): static
    {
        $this->rateLimit = $limit;

        return $this;
    }

    /** @param Closure(int): Notification $notification The toast of a run over the limit, from the seconds to wait. */
    public function rateLimitedNotificationUsing(Closure $notification): static
    {
        $this->rateLimitedNotification = $notification;

        return $this;
    }

    /** Refuses a record that changed since the page showed it. */
    public function requiresVersion(): static
    {
        $this->isVersioned = true;

        return $this;
    }

    /**
     * Offers an undo in the toast of a run, which gives each record the columns that the run changed back, unless the record
     * changed since. Say so only of an action that changes nothing beside its records' columns.
     */
    public function undoable(): static
    {
        $this->isUndoable = true;

        return $this;
    }

    /** Lets an action on one record, on a selection as a whole or on none answer with `ActionResult::download()`. */
    public function downloads(): static
    {
        $this->isDownload = true;

        return $this;
    }

    /**
     * Opens the file that the action answers with over the page, which previews what it can and offers the download. It does
     * what `downloads()` does.
     */
    public function openable(): static
    {
        $this->isOpenable = true;

        return $this->downloads();
    }

    /**
     * Lets an action on one record, on a selection as a whole or on none answer with `ActionResult::reveal()`. Only the
     * panel's pages run it: the HTTP API, the MCP server and the assistant answer that it runs there, before it does
     * anything. The panel refuses to serve when the action is also `queued()`, whose page is gone by the time it ends, or
     * `downloads()`.
     */
    public function reveals(): static
    {
        $this->isRevealing = true;

        return $this;
    }

    /** Writes every record of a bulk action's run or none, once one of them fails. */
    public function atomic(): static
    {
        $this->isAtomic = true;

        return $this;
    }

    /**
     * Runs a record's or a bulk action outside the transaction that it has otherwise, for one that calls a service, such as a
     * payment gateway: a transaction holds its locks for the length of the call, and can't take the call back. The record is
     * read and authorized again right before, but stays unlocked, and an exception undoes nothing that the action wrote.
     */
    public function withoutDatabaseTransactions(): static
    {
        $this->leavesTransactions = true;

        return $this;
    }

    /**
     * Runs the action on the queue: the request answers at once, the pages show how far it is, and a message under the bell
     * tells how it ended, with the file of an action that `downloads()`. A selection runs in jobs of 100 records.
     */
    public function queued(): static
    {
        $this->isQueued = true;

        return $this;
    }

    /** The queue that `queued()` runs the action on. */
    public function queue(string $name): static
    {
        $this->queue = $name;

        return $this->queued();
    }

    /** How long each job of a queued run may take, in place of a minute. Keep the connection's `retry_after` above it. */
    public function timeout(int $seconds): static
    {
        $this->timeout = $seconds >= 1 && $seconds <= 86_400 ? $seconds : throw new InvalidArgumentException('A job of a queued action runs for a second to a day.');

        return $this;
    }

    /** Refuses a queued run while another one of the action waits or runs, in the same panel and tenant. */
    public function withoutOverlapping(): static
    {
        $this->isExclusive = true;

        return $this;
    }

    public function keyBindings(KeyBinding ...$bindings): static
    {
        $this->keyBindings = array_values($bindings);

        return $this;
    }

    /** @param Closure(TModel): string $label */
    public function labelUsing(Closure $label): static
    {
        $this->labelOf = $label;

        return $this;
    }

    /** @param Closure(TModel): (Icon|CustomIcon) $icon */
    public function iconUsing(Closure $icon): static
    {
        $this->iconOf = $icon;

        return $this;
    }

    /** @param Closure(TModel): (Color|CustomColor) $color */
    public function colorUsing(Closure $color): static
    {
        $this->colorOf = $color;

        return $this;
    }

    /**
     * The trigger's tooltip on each record, in place of `tooltip()`, which shows for null. The message of a denial that
     * `authorizationTooltip()` shows comes first.
     *
     * @param  Closure(TModel): (string|null)  $tooltip
     */
    public function tooltipUsing(Closure $tooltip): static
    {
        $this->tooltipOf = $tooltip;

        return $this;
    }

    /**
     * The badge on the trigger's corner, read for each record. An action that runs on no record reads it after the page shows.
     *
     * @param  (Closure(TModel): (NavigationBadge|null))|(Closure(): (NavigationBadge|null))  $badge
     */
    public function countBadgeUsing(Closure $badge): static
    {
        $this->badgeOf = $badge;

        return $this;
    }

    /**
     * Shows entries of the record's own columns above the modal's fields.
     *
     * @param  Closure(Columns<TModel>): Infolist  $content
     */
    public function content(Closure $content): static
    {
        $this->content = $content;

        return $this;
    }

    /** @param Closure(TModel): string $heading */
    public function modalHeadingUsing(Closure $heading): static
    {
        $this->modalHeadingOf = $heading;

        return $this;
    }

    /** @param Closure(TModel): string $description */
    public function modalDescriptionUsing(Closure $description): static
    {
        $this->modalDescriptionOf = $description;

        return $this;
    }

    /**
     * What each row that the action runs on shows at once, until the server answers.
     *
     * @param  Closure(Columns<TModel>): RowPatch  $patch
     */
    public function optimistic(Closure $patch): static
    {
        $this->optimistic = $patch;
        $this->optimisticOf = null;

        return $this;
    }

    /**
     * As `optimistic()`, from what the record holds. The server refuses one that changed since, as `requiresVersion()` has it.
     *
     * @param  Closure(TModel, Columns<TModel>): RowPatch  $patch
     */
    public function optimisticUsing(Closure $patch): static
    {
        $this->optimistic = null;
        $this->optimisticOf = $patch;
        $this->isVersioned = true;

        return $this;
    }

    /**
     * Offers another action beside the modal's submit button, which starts from this modal's validated input and runs instead.
     *
     * @param  class-string<Action<*, *>&FooterAction>  $action
     */
    public function extraFooterAction(string $action): static
    {
        $this->footerActions[] = $action;

        return $this;
    }

    /** The title of the toast once a bulk action ran on every record. */
    public function successNotificationTitle(string $title): static
    {
        $this->successNotificationTitle = $title;

        return $this;
    }

    /** The title of the toast once a bulk action left a record. */
    public function failureNotificationTitle(string $title): static
    {
        $this->failureNotificationTitle = $title;

        return $this;
    }
}
