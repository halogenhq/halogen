<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Enums\Amenity;
use App\Enums\CommentStatus;
use App\Enums\IssueStatus;
use App\Enums\Stage;
use App\Models\Comment;
use App\Models\Issue;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Tag;
use App\Models\User;
use App\Models\Venue;
use Halogen\ActivityLog\ActivityLogEntry;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Seeder;
use Illuminate\Support\Carbon;
use Illuminate\Support\Str;

/** The staff's last week, oldest first, as the panel logs it: the newest entry of a field says what its record holds. */
final class ActivitySeeder extends Seeder
{
    use SeedsRecords;

    private const string HEADLINE = 'Why open source needs funding';

    private const string TEASER = "Maintainers can't live on stars.";

    private const string BLURRED = 'hanoi-meetup-blurred.jpg';

    // The log reads its entries by their keys, so those of one minute are a millisecond apart.
    private int $place = 0;

    public function run(): void
    {
        [$linh, $minh, $an, $chi] = array_map($this->member(...), ['test@example.com', 'editor@example.com', 'author@example.com', 'moderator@example.com']);
        [$forge, $anvil] = [$this->publication('forge'), $this->publication('anvil')];
        [$testing, $planning, $funding, $typescript] = array_map(
            fn (string $title): Post => Post::query()->where('title', $title)->sole(),
            ['The case for property-based testing', 'The case for query planning', 'The case for open-source funding', 'The case for TypeScript 6'],
        );
        $next = Issue::query()->whereBelongsTo($forge)->where('number', 5)->sole();
        $firmware = Issue::query()->whereBelongsTo($anvil)->where('number', 2)->sole();
        $approved = [['status', CommentStatus::Pending, CommentStatus::Approved]];
        $submitted = [['stage', Stage::Draft, Stage::InReview]];

        $praise = $testing->comments()->oldest('id')->get();
        $this->log($this->at(-7, 2, 10), $chi, $forge, 'approve', 'comments', $praise->firstOrFail(), $approved);
        $selected = $this->at(-7, 8, 30);
        foreach ($praise->slice(2) as $comment) {
            $this->log($selected, $chi, $forge, 'approve-selected', 'comments', $comment, $approved, batch: self::ulid($selected));
        }
        $this->log($this->at(-6, 2, 40), $minh, $anvil, 'updated', 'tags', Tag::query()->whereBelongsTo($anvil)->where('name', 'RISC-V')->sole(), [['handle', 'risc-v']]);
        $this->log($this->at(-6, 7, 15), $linh, $forge, 'page_saved', 'website/settings', changes: [['tagline', 'Software, made by the people who make it.', 'Software, written well.']]);
        $this->log($this->at(-5, 9), $minh, $forge, 'submit-for-review', 'posts', $planning, $submitted);
        $this->log($this->at(-4, 1, 52), $linh, null, 'logged_in', changes: [['ip', null, '192.0.2.10']]);
        $this->log($this->at(-4, 2), $linh, $forge, 'publish', 'posts', $planning, [['stage', Stage::InReview], ['published', false], ['published_at', null]]);
        $this->log($this->at(-4, 9, 10), $chi, $forge, 'mark-as-spam', 'comments', $planning->comments()->oldest('id')->firstOrFail(), [['status', CommentStatus::Pending]]);
        $this->log($this->at(-3, 3), $linh, $forge, 'created', 'posts', $funding, [
            ['title', null, self::HEADLINE], ['excerpt', null, self::TEASER], ['content', null], ['category_id', null], ['reading_time', null],
            ['stage', null, Stage::Draft], ['published', null], ['visibility', null], ['comments_enabled', null], ['featured', null],
        ], self::HEADLINE);
        $this->log($this->at(-3, 9), $linh, $forge, 'submit-for-review', 'posts', $funding, $submitted, self::HEADLINE);
        $this->log($this->at(-3, 10, 20), $minh, $forge, 'updated', 'posts', $funding, [['title', self::HEADLINE], ['excerpt', self::TEASER], ['reviewer_id', null], ['stage', Stage::InReview]]);
        $this->log($this->at(-3, 10, 20), $minh, $forge, 'reindexed', 'posts', $funding);
        $this->log($this->at(-2, 1), $linh, $forge, 'created', 'issues', $next, [
            ['number', null], ['subject', null], ['preheader', null, ['en' => 'Next week in Hanoi']], ['lead_type', null], ['lead_id', null],
            ['intro', null], ['sections', null], ['track_opens', null], ['status', null, IssueStatus::Draft],
        ]);
        $this->log($this->at(-2, 4, 30), $minh, $forge, 'updated', 'issues', $next, [['preheader', ['en' => 'Next week in Hanoi']], ['status', IssueStatus::Draft], ['send_at', null]]);
        $this->log($this->at(-2, 4, 40), $minh, $forge, 'send-test-issue', 'issues', $next);
        $this->log($this->at(-2, 7), $minh, $forge, 'deleted', 'media', self::BLURRED, [['name', self::BLURRED, null]], self::BLURRED);
        $this->log($this->at(-1, 1), $linh, $anvil, 'created', 'issues', $firmware, [
            ['number', null], ['subject', null], ['preheader', null], ['intro', null], ['sections', null], ['track_opens', null], ['status', null],
        ]);
        $this->log($this->at(-1, 2, 30), $chi, $forge, 'updated', 'venues', Venue::query()->where('name', 'The Forge Loft')->sole(), [['capacity', 60], ['amenities', [Amenity::Wifi, Amenity::Projector]]]);
        $this->log($this->at(-1, 4), $an, $forge, 'updated', 'posts', $typescript, [['excerpt', 'What TypeScript 6 brings, and what it breaks.']]);
        $this->log($this->at(-1, 4), $an, $forge, 'reindexed', 'posts', $typescript);
        $this->log($this->at(-1, 10, 31), $chi, null, 'logged_out');
    }

    /**
     * A change without a new value takes the record's, and `$title` is what the record was called by then.
     *
     * @param  list<array{0: string, 1: mixed, 2?: mixed}>  $changes
     */
    private function log(Carbon $at, User $actor, ?Publication $tenant, string $event, ?string $resource = null, Comment|Issue|Post|Tag|Venue|string|null $record = null, array $changes = [], ?string $title = null, ?string $batch = null): void
    {
        $held = $record instanceof Model ? $record->attributesToArray() : [];
        ActivityLogEntry::query()->forceCreate([
            'id' => Str::lower(self::ulid($at->copy()->addMilliseconds($this->place++))),
            'user_id' => (string) $actor->id,
            'panel' => 'admin',
            'resource' => $resource,
            'record_key' => $record instanceof Model ? (string) $record->id : $record,
            'record_title' => $title ?? match (true) {
                // Chi reads the panel in Vietnamese, in which her entries name the comments.
                $record instanceof Comment => "Bình luận của {$record->author_name} về {$record->post?->title}",
                $record instanceof Issue => $record->subject,
                $record instanceof Post => $record->title,
                $record instanceof Tag, $record instanceof Venue => $record->name,
                default => null,
            },
            'event' => $event,
            'batch' => $batch,
            'tenant' => $tenant === null ? null : (string) $tenant->id,
            'changes' => array_map(fn (array $change): array => [
                'field' => $change[0],
                'old' => $change[1],
                'new' => array_key_exists(2, $change) ? $change[2] : data_get($held, $change[0]),
            ], $changes),
            'created_at' => $at,
        ]);
    }

    /** The key of that moment, with no random part, so that each run writes the same. */
    private static function ulid(Carbon $moment): string
    {
        return substr((string) Str::ulid($moment), 0, 10).str_repeat('0', 16);
    }
}
