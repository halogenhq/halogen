<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * An address of the website that leads to another: one that a renamed record left behind, or one that somebody added.
 *
 * @property int $id
 * @property string|null $owner_type The morph class of the record whose old address it is. Null for one added by hand.
 * @property string|null $owner_id
 * @property string $from_path The old path, such as `/blog/rust-in-2026`, or a section of the website, such as `/blog/*`.
 * @property string $to_path A path, or an address of one of the plugin's `externalOrigins()`.
 * @property RedirectStatus $status
 * @property int $hits How many visits it answered.
 * @property Carbon|null $last_hit_at
 * @property Carbon|null $created_at
 * @property Carbon|null $updated_at
 */
#[UsePolicy(RedirectPolicy::class)]
final class Redirect extends Model
{
    // Apart from a table that the application names `redirects`.
    protected $table = 'halogen_redirects';

    protected $attributes = ['status' => RedirectStatus::Permanent->value, 'hits' => 0];

    /** @var list<string> */
    protected $fillable = ['owner_type', 'owner_id', 'from_path', 'to_path', 'status'];

    /** @return Collection<int, self> The redirects that the record keeps from its renames, the oldest first. */
    public static function of(Model $record): Collection
    {
        return self::ofRecord($record)->orderBy('id')->get();
    }

    /**
     * @internal
     *
     * @return Builder<self>
     */
    public static function ofRecord(Model $record): Builder
    {
        $key = $record->getKey();

        return self::query()->where('owner_type', $record->getMorphClass())->where('owner_id', is_scalar($key) ? (string) $key : '');
    }

    /** @internal Moves the redirects that lead to it on to where it leads, and forgets the missing pages that it answers. */
    public function settle(): void
    {
        if ($this->status === RedirectStatus::Permanent && Address::section($this->from_path) === null) {
            self::query()->where('to_path', $this->from_path)->whereKeyNot($this->id)->update(['to_path' => $this->to_path]);
        }
        MissingPage::forget($this->from_path);
    }

    protected function casts(): array
    {
        return ['status' => RedirectStatus::class, 'hits' => 'integer', 'last_hit_at' => 'datetime'];
    }
}
