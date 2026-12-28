<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Enums\IssueStatus;
use App\Enums\SubscriberStatus;
use App\Models\Delivery;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use Illuminate\Database\Seeder;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;

final class AudienceSeeder extends Seeder
{
    use SeedsRecords;

    private const array FIRST_NAMES = [
        'Anh', 'Binh', 'Chau', 'Dao', 'Giang', 'Hieu', 'Huong', 'Khanh', 'Linh', 'Long',
        'Mai', 'Nam', 'Nhung', 'Phuc', 'Quynh', 'Tam', 'Thao', 'Trang', 'Viet', 'Yen',
    ];

    private const array LAST_NAMES = [
        'Nguyen', 'Tran', 'Le', 'Pham', 'Hoang', 'Huynh', 'Phan', 'Vu', 'Vo', 'Dang', 'Bui', 'Do', 'Ho',
        'Ngo', 'Duong', 'Ly', 'Tan', 'Lim', 'Wong', 'Singh', 'Kumar', 'Silva', 'Garcia', 'Muller', 'Smith',
    ];

    /**
     * How many readers join on a day, by how long ago it was in the 28 days between two issues: most as one goes out and
     * readers pass it on, and some more with a big story.
     */
    private const array SIGN_UPS = [5, 2, 1, 0, 2, 2, 1, 0, 0, 1, 4, 2, 1, 1, 0, 1, 1, 1, 3, 1, 0, 1, 1, 0, 2, 3, 4, 5];

    private const array EDITIONS = ['weekly', 'releases', 'events', 'careers'];

    /** A draft's preheader waits for its Vietnamese. */
    private const array ISSUES = [
        [
            'subject' => 'Rust 1.92 lands',
            'preheader' => ['en' => 'Plus: a year of Rust in production', 'vi' => 'Thêm: một năm chạy Rust trong sản xuất'],
            'intro' => "The release we've been waiting for is here.",
            'post' => 'Rust 1.92: what changed',
        ],
        [
            'subject' => 'Faster queries, fewer indexes',
            'preheader' => ['en' => 'Our PostgreSQL workshop, written up', 'vi' => 'Ghi chép buổi workshop PostgreSQL của chúng tôi'],
            'intro' => 'Bring a slow query to our next workshop.',
            'meetup' => 'Hands-on PostgreSQL tuning',
        ],
        [
            'subject' => 'Forms everyone can fill in',
            'preheader' => ['en' => 'Accessible React, step by step', 'vi' => 'React dễ tiếp cận, từng bước một'],
            'intro' => "Accessibility is a feature. Here's how to ship it.",
            'post' => 'A field guide to accessible forms',
        ],
        [
            'subject' => 'Admin panels, type-safe',
            'preheader' => ['en' => 'Watch the stream again', 'vi' => 'Xem lại buổi phát trực tiếp'],
            'intro' => 'Thanks to everyone who joined us online.',
            'meetup' => 'Type-safe admin panels',
        ],
        [
            'subject' => 'WebAssembly beyond the browser',
            'preheader' => ['en' => 'Next week in Hanoi', 'vi' => 'Tuần sau tại Hà Nội'],
            'intro' => 'Our next meetup is about the server side of WebAssembly.',
            'meetup' => 'WebAssembly beyond the browser',
        ],
        [
            'subject' => 'The year in review',
            'preheader' => ['en' => 'Our best stories of the year'],
            'intro' => "A draft of the year's last issue.",
        ],
    ];

    private const array ANVIL_ISSUES = [
        [
            'subject' => 'Rust on the ESP32',
            'preheader' => ['en' => 'Plus: six RISC-V boards on our bench', 'vi' => 'Thêm: sáu bo mạch RISC-V trên bàn thử của chúng tôi'],
            'intro' => 'Our first issue, for everyone who builds the hardware and the code on it.',
            'post' => 'Rust on the ESP32-C6, a field guide',
        ],
        [
            'subject' => 'Firmware that updates itself',
            'preheader' => ['en' => 'Over the air, and back again'],
            'intro' => 'A draft of our second issue.',
        ],
    ];

    // The readers whom each of The Forge's sent issues went to.
    private const array READERS = [488, 492, 494, 495];

    /** What the newsletter's provider reported. The third issue tracks no opens, and the fourth waits for its report. */
    private const array DELIVERIES = [
        ['delivered' => 482, 'opened' => 213, 'bounced' => 6],
        ['delivered' => 488, 'opened' => 197, 'bounced' => 4],
        ['delivered' => 491, 'opened' => 0, 'bounced' => 3],
    ];

    public function run(): void
    {
        $forge = $this->publication('forge');
        Subscriber::query()->insert(array_replace($this->subscribers($forge, 500), $this->launchYear($forge)));
        foreach (self::ISSUES as $index => $issue) {
            $number = $index + 1;
            $created = $this->issue($forge, $number, $issue, [
                // The note greets each reader by name.
                'intro' => "<p>Hi <span data-type=\"mergeTag\" data-id=\"first_name\">{{ First name }}</span>,</p><p>{$issue['intro']}</p>",
                'track_opens' => $number !== 3,
                ...match (true) {
                    isset(self::READERS[$index]) => [
                        'status' => IssueStatus::Sent,
                        'sent_at' => $this->at(-28 * (5 - $number), 1),
                        'readers' => self::READERS[$index],
                        'reached' => self::READERS[$index],
                        'created_at' => $this->at(-28 * (5 - $number) - 3, 1),
                    ],
                    $number === 5 => ['status' => IssueStatus::Scheduled, 'send_at' => $this->at(3, 1), 'created_at' => $this->at(-2, 1)],
                    default => ['status' => IssueStatus::Draft, 'created_at' => $this->at(-1, 1)],
                },
            ]);
            if ($number === 5) {
                $this->planningThread($created);
            }
            if (isset(self::DELIVERIES[$index])) {
                Delivery::query()->create(['issue_id' => $created->id, ...self::DELIVERIES[$index]]);
            }
        }

        // The Anvil's readers also read The Forge, under the same addresses.
        $anvil = $this->publication('anvil');
        Subscriber::query()->insert($this->subscribers($anvil, 60));
        [$first, $second] = self::ANVIL_ISSUES;
        $this->issue($anvil, 1, $first, [
            'intro' => "<p>{$first['intro']}</p>",
            'status' => IssueStatus::Sent,
            'sent_at' => $this->at(-14, 1),
            'readers' => 45,
            'reached' => 45,
            'created_at' => $this->at(-17, 1),
        ]);
        $this->issue($anvil, 2, $second, ['intro' => "<p>{$second['intro']}</p>", 'status' => IssueStatus::Draft, 'created_at' => $this->at(-1, 1)]);
    }

    /**
     * @param  array{subject: string, preheader: array<string, string>, intro: string, post?: string, meetup?: string}  $issue
     * @param  array<string, mixed>  $attributes
     */
    private function issue(Publication $publication, int $number, array $issue, array $attributes): Issue
    {
        $created = new Issue([
            'publication_id' => $publication->id,
            'number' => $number,
            'subject' => $issue['subject'],
            'preheader' => $issue['preheader'],
            'sections' => $this->sections($issue['subject']),
            ...$attributes,
        ]);
        $created->lead()->associate(match (true) {
            isset($issue['post']) => Post::query()->whereBelongsTo($publication)->where('title', $issue['post'])->firstOrFail(),
            isset($issue['meetup']) => Meetup::query()->where('title', $issue['meetup'])->firstOrFail(),
            default => null,
        });
        $created->save();

        return $created;
    }

    /** @return list<array{type: string, data: array<string, string|null>}> */
    private function sections(string $subject): array
    {
        return [
            ['type' => 'heading', 'data' => ['content' => $subject]],
            ['type' => 'story', 'data' => [
                'post_id' => null,
                'title' => "{$subject}: the full story",
                'summary' => "The week's lead story, from the magazine.",
                'url' => 'https://example.com/posts',
            ]],
            ['type' => 'story', 'data' => [
                'post_id' => null,
                'title' => 'From the community',
                'summary' => 'What readers built, asked and shared.',
                'url' => 'https://example.com/community',
            ]],
            ['type' => 'sponsor', 'data' => [
                'name' => 'Anvil Cloud',
                'url' => 'https://example.com/anvil-cloud',
                'blurb' => 'Hosting for teams who ship on Fridays.',
                'logo' => null,
            ]],
        ];
    }

    /**
     * Most are subscribed, and the newest come last.
     *
     * @return list<array<string, mixed>>
     */
    private function subscribers(Publication $publication, int $count): array
    {
        $rows = [];
        $daysAgo = $this->joinedDaysAgo();
        foreach (range(0, $count - 1) as $index) {
            $joined = $this->at(-$daysAgo[499 - $index], $index % 14 + 1, $index % 60);
            $rows[] = $this->subscriber($publication, $index, $joined);
        }

        return $rows;
    }

    /**
     * How many days ago each of 500 readers joined, the newest first: fewer the longer ago.
     *
     * @return list<int>
     */
    private function joinedDaysAgo(): array
    {
        $days = [];
        for ($day = 1; count($days) < 500; $day++) {
            array_push($days, ...array_fill(0, intdiv(self::SIGN_UPS[$day % 28] * (730 - $day) + 365, 730), $day));
        }

        return $days;
    }

    /**
     * The Forge's first readers joined at the edges of 2024 in Hanoi, which a filter in the panel's zone and one in UTC
     * count apart: 14 as the year began, 14 in its last minute and 7 as 2025 began.
     *
     * @return list<array<string, mixed>>
     */
    private function launchYear(Publication $publication): array
    {
        $rows = [];
        foreach ([['2024-01-01 00:00', 14], ['2024-12-31 23:59', 14], ['2025-01-01 00:00', 7]] as [$moment, $readers]) {
            foreach (range(1, $readers) as $ignored) {
                $rows[] = $this->subscriber($publication, count($rows), Carbon::parse($moment, 'Asia/Ho_Chi_Minh')->utc());
            }
        }

        return $rows;
    }

    /** @return array<string, mixed> */
    private function subscriber(Publication $publication, int $index, Carbon $joined): array
    {
        // Past the first 40, whom the HTTP cases find by name, the names come in no order.
        $named = $index < 40 ? $index : 40 + ($index - 40) * 187 % 460;
        $first = self::FIRST_NAMES[$named % 20];
        $last = self::LAST_NAMES[intdiv($named, 20)];
        $status = match (true) {
            $index % 10 === 1 => SubscriberStatus::Unsubscribed,
            $index % 10 === 3 => SubscriberStatus::Pending,
            $index % 10 === 7 && $index % 4 === 3 => SubscriberStatus::Bounced,
            default => SubscriberStatus::Subscribed,
        };
        $editions = $index % 15 + 1;

        return [
            'publication_id' => $publication->id,
            'email' => strtolower("{$first}.{$last}@example.net"),
            'first_name' => $first,
            'last_name' => $index % 17 === 0 ? null : $last,
            'status' => $status->value,
            'interests' => json_encode(array_values(array_filter(self::EDITIONS, fn (int $bit): bool => ($editions & 1 << $bit) !== 0, ARRAY_FILTER_USE_KEY))),
            'locale' => $index % 3 === 0 ? 'en' : 'vi',
            'source' => match ($index % 7) {
                0 => 'import',
                1 => 'panel',
                default => 'website',
            },
            'confirmed_at' => $status === SubscriberStatus::Pending ? null : $joined->copy()->addHours(2),
            'created_at' => $joined,
            'updated_at' => $joined,
        ];
    }

    /** The editors' thread on the next issue, which leads with the Hanoi meetup. */
    private function planningThread(Issue $issue): void
    {
        [$admin, $editor] = [$this->member('test@example.com'), $this->member('editor@example.com')];
        $lead = null;
        foreach ([
            [$admin, 2, 'The Hanoi meetup is confirmed. @Minh Nguyen, can we lead with its WebAssembly story?', [$editor->id]],
            [$editor, 4, "Yes. I'll move the sponsor below it and keep the year in review for the last issue.", []],
        ] as [$author, $hour, $body, $mentions]) {
            $at = $this->at(-2, $hour);
            $id = (string) Str::ulid($at);
            DB::table('halogen_discussion_messages')->insert([
                'id' => $id,
                'panel' => '/admin',
                'context_type' => 'issues',
                'context_key' => (string) $issue->id,
                'parent_id' => $lead,
                'user_id' => $author->id,
                'body' => $body,
                'mentions' => json_encode($mentions, JSON_THROW_ON_ERROR),
                'created_at' => $at,
            ]);
            $lead ??= $id;
        }
    }
}
