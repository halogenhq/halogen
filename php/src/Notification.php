<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Broadcasting\Channels;
use Halogen\Events\NotificationBroadcast;
use Halogen\Form\Markdown;
use Halogen\Icons\IconDrawings;
use Halogen\Notifications\StoredNotification;
use Halogen\Schema\Absent;
use Halogen\Schema\Action;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Notification as Toast;
use Halogen\Schema\Status;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Translation\HasLocalePreference;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Facades\Notification as Notifications;
use Illuminate\Support\Traits\Localizable;
use Inertia\Inertia;
use InvalidArgumentException;
use LogicException;

/**
 * A toast on the next page that the user sees, or a message that a user finds under the panel's bell.
 *
 * Give the words of a message to somebody else as closures, which run in their language.
 */
final class Notification
{
    use Localizable;

    /** The type of the messages under the bell, for the `databaseType()` of a notification class of your own. */
    public const string TYPE = 'halogen';

    private Status $status = Status::Info;

    private string|Markdown|Closure|null $body = null;

    private Color|CustomColor|null $color = null;

    private Icon|CustomIcon|null $icon = null;

    private Color|CustomColor|null $iconColor = null;

    /** @var int|'persistent'|null */
    private int|string|null $duration = null;

    /** @var list<NotificationAction|Action> */
    private array $actions = [];

    private ?string $requestId = null;

    private function __construct(private readonly string|Closure $title) {}

    /** @param string|Closure(): string $title */
    public static function make(string|Closure $title): self
    {
        return new self($title);
    }

    public function status(Status $status): self
    {
        $this->status = $status;

        return $this;
    }

    /** @param string|Markdown|Closure(): (string|Markdown) $body */
    public function body(string|Markdown|Closure $body): self
    {
        $this->body = $body;

        return $this;
    }

    /** The status's, unless set. */
    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /** The status's, unless set. */
    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    public function iconColor(Color|CustomColor $color): self
    {
        $this->iconColor = $color;

        return $this;
    }

    /** How long the toast stays. */
    public function duration(int $seconds): self
    {
        $this->duration = $seconds > 0 ? $seconds * 1000 : throw new InvalidArgumentException('A toast stays for at least one second. One that stays is `persistent()`.');

        return $this;
    }

    /** The toast stays until the user closes it. */
    public function persistent(): self
    {
        $this->duration = 'persistent';

        return $this;
    }

    /** @param list<NotificationAction> $actions */
    public function actions(array $actions): self
    {
        $this->actions = $actions;

        return $this;
    }

    /** @internal */
    public function action(Action $action): self
    {
        $this->actions[] = $action;

        return $this;
    }

    /** @internal */
    public function requestId(string $id): self
    {
        $this->requestId = $id;

        return $this;
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function actionNames(): array
    {
        return array_map(fn (NotificationAction|Action $action): string => ($action instanceof Action ? $action : $action->toSchema())->name, $this->actions);
    }

    /** @internal */
    public function toSchema(): Toast
    {
        /** @var string $title */
        $title = value($this->title);
        /** @var string|Markdown|null $body */
        $body = value($this->body);
        $actions = array_map(fn (NotificationAction|Action $action): Action => $action instanceof Action ? $action : $action->toSchema(), $this->actions);

        return new Toast(
            $this->status,
            $title,
            actions: $actions === [] ? Absent::Property : $actions,
            body: is_string($body) ? $body : Absent::Property,
            bodyHtml: $body instanceof Markdown ? $body->toHtml() : Absent::Property,
            color: $this->color ?? Absent::Property,
            duration: $this->duration ?? Absent::Property,
            icon: $this->icon ?? Absent::Property,
            iconColor: $this->iconColor ?? Absent::Property,
            requestId: $this->requestId ?? Absent::Property,
        );
    }

    /**
     * What the bell shows, for the `toDatabase()` of a notification class of your own, whose `databaseType()` is `TYPE`.
     *
     * @return array<string, mixed>
     */
    public function toArray(): array
    {
        /** @var array<string, mixed> */
        return json_decode((string) json_encode($this->toSchema(), JSON_THROW_ON_ERROR), true);
    }

    public function send(): void
    {
        $flashed = Inertia::getFlashed();
        [$toasts, $icons] = [$flashed['toasts'] ?? [], $flashed['iconNodes'] ?? []];
        $toast = $this->toSchema();
        // As an array, since a session keeps JSON.
        $drawings = json_decode((string) json_encode(IconDrawings::in($toast), JSON_THROW_ON_ERROR), true);

        Inertia::flash('toasts', [...(is_array($toasts) ? $toasts : []), $this->toArray()]);
        if (is_array($drawings)) {
            Inertia::flash('iconNodes', [...(is_array($icons) ? $icons : []), ...$drawings]);
        }
    }

    /**
     * Keeps the message under the bell of a user, or of each. An open transaction that rolls back takes it along.
     *
     * @param  (Model&Authenticatable)|iterable<Model&Authenticatable>  $users
     */
    public function sendToDatabase(Model|iterable $users): void
    {
        foreach ($this->stored($users) as [$user, $stored]) {
            Notifications::sendNow($user, $stored);
        }
    }

    /**
     * Keeps it from the queue, once the open transaction commits.
     *
     * @param  (Model&Authenticatable)|iterable<Model&Authenticatable>  $users
     */
    public function queueToDatabase(Model|iterable $users): void
    {
        foreach ($this->stored($users) as [$user, $stored]) {
            Notifications::send($user, $stored->afterCommit());
        }
    }

    /**
     * Shows it as a toast on the pages that a user has open, or that each has, in a panel with `broadcasting()`, and counts
     * the messages under their bell again. A page that is closed misses it, so `sendToDatabase()` keeps it for them too. An
     * open transaction that rolls back takes it along.
     *
     * @param  (Model&Authenticatable)|iterable<Model&Authenticatable>  $users
     */
    public function broadcast(Model|iterable $users): void
    {
        foreach (self::each($users) as $user) {
            $channel = Channels::user(app(Panels::class), $user);
            if ($channel !== null) {
                event(new NotificationBroadcast($channel, $this->worded($user, $this->drawn(...))));
            }
        }
    }

    /** @return array<string, mixed> The message with the drawings of its icons, for a page that lacks them. */
    private function drawn(): array
    {
        $toast = $this->toSchema();
        $drawings = json_decode((string) json_encode(IconDrawings::in($toast), JSON_THROW_ON_ERROR), true);

        return [...$this->toArray(), ...($drawings === null ? [] : ['iconNodes' => $drawings])];
    }

    /**
     * @internal
     *
     * @return array<string, mixed> What `sendToDatabase()` keeps for the user.
     */
    public function storedFor(Model&Authenticatable $user): array
    {
        return $this->worded($user, $this->toArray(...));
    }

    /**
     * @param  Closure(): array<string, mixed>  $message
     * @return array<string, mixed> In the user's language.
     */
    private function worded(Model&Authenticatable $user, Closure $message): array
    {
        /** @var array<string, mixed> */
        return $this->withLocale($user instanceof HasLocalePreference ? $user->preferredLocale() : null, $message);
    }

    /**
     * @param  (Model&Authenticatable)|iterable<Model&Authenticatable>  $users
     * @return iterable<Model&Authenticatable>
     */
    private static function each(Model|iterable $users): iterable
    {
        /** @var iterable<Model&Authenticatable> */
        return $users instanceof Model ? [$users] : $users;
    }

    /**
     * Worded in each user's language before any of them is notified.
     *
     * @param  (Model&Authenticatable)|iterable<Model&Authenticatable>  $users
     * @return list<array{Model&Authenticatable, StoredNotification}>
     */
    private function stored(Model|iterable $users): array
    {
        $stored = [];
        foreach (self::each($users) as $user) {
            if (! method_exists($user, 'routeNotificationFor') || ! method_exists($user, 'notifications')) {
                throw new LogicException($user::class.' keeps no notifications: use '.Notifiable::class.' on it.');
            }
            $stored[] = [$user, new StoredNotification($this->storedFor($user))];
        }

        return $stored;
    }
}
