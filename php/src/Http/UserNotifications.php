<?php

declare(strict_types=1);

namespace Halogen\Http;

use Carbon\CarbonInterface;
use Halogen\Icons\IconDrawings;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Icon;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Http\Request;
use Illuminate\Notifications\DatabaseNotification;
use Illuminate\Notifications\Notifiable;
use Illuminate\Pagination\Cursor;
use Illuminate\Support\Str;
use Inertia\ScrollMetadata;
use LogicException;
use Throwable;

/**
 * The messages under the bell: a user's own, and of Halogen's type alone, since the table may hold others of the host's.
 *
 * @internal
 */
final class UserNotifications
{
    private const string CURSOR = 'notifications';

    private const int PER_PAGE = 20;

    /** @return Builder<DatabaseNotification> */
    public function of(Authenticatable $user): Builder
    {
        if (! $user instanceof Model || ! method_exists($user, 'notifications')) {
            throw new LogicException($user::class.' keeps no notifications: use '.Notifiable::class.' on it.');
        }
        /** @var MorphMany<DatabaseNotification, Model> $notifications */
        $notifications = $user->notifications();

        return $notifications->getQuery()->reorder()->where('type', Notification::TYPE);
    }

    /**
     * What keeps the panel's bell from working in the migrated database.
     *
     * @return list<string>
     */
    public function problems(PanelDefinition $panel): array
    {
        if (! $panel->notifications->isStored) {
            return [];
        }
        $class = config('auth.providers.'.config()->string("auth.guards.{$panel->guard}.provider").'.model');
        $user = is_string($class) && is_a($class, Model::class, true) ? new $class : null;
        if (! $user instanceof Authenticatable || ! method_exists($user, 'notifications')) {
            return ["The [{$panel->id}] panel has databaseNotifications(), and its users keep none: use ".Notifiable::class.' on their model.'];
        }
        $stored = $this->of($user)->getModel();

        return $stored->getConnection()->getSchemaBuilder()->hasTable($stored->getTable())
            ? []
            : ["The [{$panel->id}] panel has databaseNotifications(), and the database no [{$stored->getTable()}] table: run `php artisan make:notifications-table` and migrate."];
    }

    /** Laravel gives each a UUID, and a database may refuse to compare one with other text. */
    public function find(Authenticatable $user, string $id): DatabaseNotification
    {
        abort_unless(Str::isUuid($id), 404);

        return $this->of($user)->whereKey($id)->first() ?? abort(404);
    }

    /** Null where it can't be read: a page doesn't fail for its bell. */
    public function unread(Authenticatable $user): ?int
    {
        try {
            return $this->of($user)->whereNull('read_at')->count();
        } catch (Throwable $failure) {
            report($failure);

            return null;
        }
    }

    /** @return OptionalScroll<*> */
    public function page(Authenticatable $user, Request $request): OptionalScroll
    {
        $metadata = null;
        $cursor = $this->cursor($request);
        $page = function () use ($user, $cursor, &$metadata): array {
            $found = $this->of($user)->orderByDesc('created_at')->orderByDesc('id')
                // Null would read the request's own.
                ->cursorPaginate(self::PER_PAGE, cursorName: self::CURSOR, cursor: $cursor ?? '');
            $metadata = new ScrollMetadata(self::CURSOR, $found->previousCursor()?->encode(), $found->nextCursor()?->encode(), $cursor?->encode() ?? 1);
            $data = array_map(fn (DatabaseNotification $row): array => array_filter([
                'id' => $row->getKey(),
                'createdAt' => $this->moment($row, 'created_at'),
                'notification' => $row->getAttribute('data'),
                'readAt' => $this->moment($row, 'read_at'),
            ], fn (mixed $value): bool => $value !== null), $found->items());

            return ['data' => $data, ...array_filter(['iconNodes' => IconDrawings::in(array_map(fn (DatabaseNotification $row): array => self::icons($row->getAttribute('data')), $found->items()))])];
        };

        return new OptionalScroll($page, metadata: function () use (&$metadata): ScrollMetadata {
            assert($metadata instanceof ScrollMetadata);

            return $metadata;
        });
    }

    private function moment(DatabaseNotification $row, string $column): ?string
    {
        $moment = $row->getAttribute($column);

        return $moment instanceof CarbonInterface ? $moment->toIso8601ZuluString() : null;
    }

    /** @return list<Icon|null> Of a stored message. */
    public static function icons(mixed $message): array
    {
        $names = [data_get($message, 'icon'), ...(array) data_get($message, 'actions.*.icon')];

        return array_map(fn (mixed $name): ?Icon => is_string($name) ? Icon::tryFrom($name) : null, array_values($names));
    }

    private function cursor(Request $request): ?Cursor
    {
        $sent = $request->query(self::CURSOR);
        $cursor = is_string($sent) ? Cursor::fromEncoded($sent) : null;
        if ($cursor === null) {
            return null;
        }
        ['created_at' => $at, 'id' => $id] = [...['created_at' => null, 'id' => null], ...$cursor->toArray()];

        return is_string($at) && preg_match('/^\d{4}-\d\d-\d\d[ T]\d\d:\d\d:\d\d(\.\d{1,6})?Z?$/D', $at) === 1 && strtotime($at) !== false && is_string($id) && Str::isUuid($id) ? $cursor : null;
    }
}
