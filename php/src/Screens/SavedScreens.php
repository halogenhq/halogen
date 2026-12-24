<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Halogen\PanelDefinition;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;

/**
 * The screens that the user may open here: their own, and those that others share.
 *
 * @internal
 */
final readonly class SavedScreens
{
    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant) {}

    /** @return list<StoredScreen> Their own first, each part by its title. */
    public function all(): array
    {
        return self::sorted($this->open());
    }

    /** @return list<StoredScreen> Those that the sidebar lists, each with its title alone. */
    public function pinned(): array
    {
        return self::sorted($this->open()->where('pinned', true)->select(['id', 'user_id', 'title']));
    }

    public function find(string $id): StoredScreen
    {
        return $this->open()->findOrFail($id);
    }

    /** One that the user may change. Another user's that they see is refused, and one that they don't is unknown. */
    public function own(string $id): StoredScreen
    {
        $screen = $this->find($id);
        abort_unless(self::isOwn($screen), 403);

        return $screen;
    }

    /** @param array<string, mixed> $screen */
    public function create(string $title, array $screen): StoredScreen
    {
        return StoredScreen::query()->create(['panel' => $this->place(), 'user_id' => Auth::id(), 'title' => $title, 'screen' => $screen, 'shared' => false, 'pinned' => false]);
    }

    public static function isOwn(StoredScreen $screen): bool
    {
        // A driver may read the key of an integer column as text.
        return (string) $screen->user_id === (string) Auth::id();
    }

    /** @return Builder<StoredScreen> */
    private function open(): Builder
    {
        return StoredScreen::query()->where('panel', $this->place())->where(fn (Builder $query): Builder => $query->where('user_id', Auth::id())->orWhere('shared', true));
    }

    /**
     * A title is encrypted, so the database orders none.
     *
     * @param  Builder<StoredScreen>  $query
     * @return list<StoredScreen>
     */
    private static function sorted(Builder $query): array
    {
        return array_values($query->get()->sortBy(fn (StoredScreen $screen): array => [! self::isOwn($screen), Str::lower($screen->title), $screen->id])->all());
    }

    private function place(): string
    {
        return $this->tenant->placeIn($this->panel->id);
    }
}
