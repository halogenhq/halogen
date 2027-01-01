<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Enums\Amenity;
use App\Enums\Audience;
use App\Enums\Level;
use App\Enums\MeetupKind;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Venue;
use Halogen\Signature\Signed;
use Halogen\Signature\SigningMethod;
use Illuminate\Database\Seeder;
use Illuminate\Support\Str;
use Spatie\Tags\Tag;

final class EventSeeder extends Seeder
{
    use SeedsRecords;

    private const array VENUES = [
        [
            'name' => 'The Forge Loft', 'address' => '12 Hang Bai, Hoan Kiem', 'city' => 'Hanoi', 'country_code' => 'VN',
            'postal_code' => '100000', 'phone' => '+842438260100', 'capacity' => 80,
            'amenities' => [Amenity::Wifi, Amenity::Projector, Amenity::StepFreeAccess],
            'details' => [['Door code', '2468#'], ['Wi-Fi', 'Forge-Guest'], ['Contact', 'Chi Vo']],
            'photos' => ['venues/hanoi-1.jpg', 'venues/hanoi-2.jpg'], 'latitude' => 21.0245, 'longitude' => 105.8532,
        ],
        [
            'name' => 'Saigon Assembly Hall', 'address' => '45 Le Loi, District 1', 'city' => 'Ho Chi Minh City', 'country_code' => 'VN',
            'postal_code' => '700000', 'phone' => '+842838220200', 'capacity' => 150,
            'amenities' => [Amenity::Wifi, Amenity::Projector, Amenity::Parking, Amenity::StepFreeAccess],
            'details' => [['Contact', 'Front desk, ground floor'], ['Wi-Fi', 'Assembly-Events']],
            'photos' => ['venues/saigon-1.jpg', 'venues/saigon-2.jpg'], 'latitude' => 10.7731, 'longitude' => 106.7009,
        ],
        [
            'name' => 'Han River Studio', 'address' => '88 Bach Dang, Hai Chau', 'city' => 'Da Nang', 'country_code' => 'VN',
            'postal_code' => '550000', 'phone' => '+842363820300', 'capacity' => 40,
            'amenities' => [Amenity::Wifi, Amenity::Parking],
            'details' => [['Door code', '1357'], ['Wi-Fi', 'HanRiver']],
            'photos' => ['venues/da-nang-1.jpg', 'venues/da-nang-2.jpg'], 'latitude' => 16.0678, 'longitude' => 108.2244,
        ],
        [
            'name' => 'Marina Commons', 'address' => '1 Straits View', 'city' => 'Singapore', 'country_code' => 'SG',
            'postal_code' => '018989', 'phone' => '+6568000400', 'capacity' => 120,
            'amenities' => [Amenity::Wifi, Amenity::Projector, Amenity::StepFreeAccess],
            'details' => [['Contact', 'Level 3 reception'], ['Wi-Fi', 'Commons-Guest']],
            'photos' => ['venues/singapore-1.jpg', 'venues/singapore-2.jpg'], 'latitude' => 1.2789, 'longitude' => 103.8536,
        ],
    ];

    /**
     * `days` counts from the run's date. A speaker is a name, a topic, minutes, an email and a GitHub name, and a slot a
     * title, Hanoi's hour and minute, and minutes.
     */
    private const array MEETUPS = [
        [
            'title' => 'Rust in production: the first year', 'kind' => MeetupKind::Talk, 'level' => Level::Intermediate,
            'venue' => 0, 'days' => -120, 'capacity' => 80, 'reserved_seats' => 6, 'price' => null,
            'topics' => ['Rust', 'Operations'], 'keywords' => 'rust,production,hanoi',
            'languages' => ['vi', 'en'], 'audiences' => [Audience::Experts, Audience::Teams],
            'blurb' => 'Two teams look back on a year of running Rust services.',
            'speakers' => [
                ['Lan Phan', 'Shipping Rust to production', 30, 'lan.phan@example.net', 'lanphan'],
                ['Marco Rossi', 'Observability without a GC', 25, null, 'mrossi'],
            ],
            'agenda' => [
                ['Doors open', 18, 0, 30],
                ['Shipping Rust to production', 18, 30, 30],
                ['Observability without a GC', 19, 0, 25],
                ['Questions and drinks', 19, 30, 45],
            ],
        ],
        [
            'title' => 'Hands-on PostgreSQL tuning', 'kind' => MeetupKind::Workshop, 'level' => Level::Advanced,
            'venue' => 1, 'days' => -90, 'capacity' => 30, 'reserved_seats' => 4, 'price' => 150_000,
            'topics' => ['PostgreSQL', 'Performance'], 'keywords' => 'postgresql,tuning,workshop',
            'languages' => ['en'], 'audiences' => [Audience::Experts],
            'blurb' => 'Bring a laptop and a slow query; leave with a fast one.',
            'speakers' => [['Aisha Rahman', 'Reading query plans', 90, 'aisha.rahman@example.net', null]],
            'agenda' => [
                ['Setup', 9, 0, 30],
                ['Reading query plans', 9, 30, 90],
                ['Indexes that pay', 11, 0, 60],
            ],
        ],
        [
            'title' => 'The Forge summer social', 'kind' => MeetupKind::Social, 'level' => Level::Open,
            'venue' => 2, 'days' => -60, 'capacity' => null, 'reserved_seats' => 0, 'price' => null,
            'topics' => ['Community'], 'keywords' => null,
            'languages' => ['vi'], 'audiences' => [Audience::Beginners, Audience::Students, Audience::Teams],
            'blurb' => 'Readers, writers and editors by the river.',
            'speakers' => [],
            'agenda' => [
                ['Welcome', 17, 30, 15],
                ['Lightning talks', 17, 45, 45],
                ['Dinner', 18, 30, 90],
            ],
        ],
        [
            'title' => 'Accessible React forms', 'kind' => MeetupKind::Workshop, 'level' => Level::Beginner,
            'venue' => 3, 'days' => -30, 'capacity' => 40, 'reserved_seats' => 2, 'price' => null,
            'topics' => ['Frontend', 'Accessibility'], 'keywords' => 'react,accessibility,forms',
            'languages' => ['en'], 'audiences' => [Audience::Beginners, Audience::Students],
            'blurb' => 'Labels, errors and focus: forms everyone can fill in.',
            'speakers' => [['Grace Lim', 'Forms that talk', 45, 'grace.lim@example.net', 'gracelim']],
            'agenda' => [
                ['Forms that talk', 18, 30, 45],
                ['Fixing a real form', 19, 15, 60],
                ['Wrap-up', 20, 15, 15],
            ],
        ],
        [
            'title' => 'Type-safe admin panels', 'kind' => MeetupKind::Talk, 'level' => Level::Intermediate,
            'venue' => null, 'days' => -10, 'capacity' => null, 'reserved_seats' => 0, 'price' => null,
            'topics' => ['Rust', 'Laravel'], 'keywords' => 'admin,rust,laravel',
            'languages' => ['en', 'vi'], 'audiences' => [Audience::Teams],
            'blurb' => 'Declaring an admin panel in Rust, streamed from the newsroom.',
            'speakers' => [['Linh Tran', 'From schema to screen', 40, 'test@example.com', null]],
            'agenda' => [
                ['From schema to screen', 19, 0, 40],
                ['Live questions', 19, 40, 20],
                ['Roadmap', 20, 0, 15],
            ],
        ],
        [
            'title' => 'WebAssembly beyond the browser', 'kind' => MeetupKind::Talk, 'level' => Level::Intermediate,
            'venue' => 0, 'days' => 6, 'capacity' => 80, 'reserved_seats' => 8, 'price' => null,
            'topics' => ['WebAssembly', 'Rust'], 'keywords' => 'webassembly,wasi,rust',
            'languages' => ['vi', 'en'], 'audiences' => [Audience::Experts, Audience::Teams],
            'blurb' => 'Components, WASI and the server side of WebAssembly.',
            'speakers' => [
                ['Bao Le', 'Components in practice', 30, 'contributor@example.com', 'baole'],
                ['Hana Sato', 'WASI for the rest of us', 30, null, 'hanasato'],
            ],
            'agenda' => [
                ['Doors open', 18, 0, 30],
                ['Components in practice', 18, 30, 30],
                ['WASI for the rest of us', 19, 0, 30],
                ['Panel', 19, 30, 30],
                ['Drinks', 20, 0, 60],
            ],
        ],
        [
            'title' => "Year-end editors' social", 'kind' => MeetupKind::Social, 'level' => Level::Open,
            'venue' => 1, 'days' => 21, 'capacity' => 120, 'reserved_seats' => 10, 'price' => null,
            'topics' => ['Community'], 'keywords' => null,
            'languages' => ['vi', 'en'], 'audiences' => [Audience::Beginners, Audience::Teams],
            'blurb' => "The year's best stories, read by the people who wrote them.",
            'speakers' => [],
            'agenda' => [
                ['Welcome', 18, 0, 15],
                ['Readings', 18, 15, 60],
                ['Party', 19, 15, 120],
            ],
        ],
        [
            'title' => 'Masterclass: async Rust internals', 'kind' => MeetupKind::Workshop, 'level' => Level::Masterclass,
            'venue' => 0, 'days' => 35, 'capacity' => 20, 'reserved_seats' => 2, 'price' => null,
            'topics' => ['Rust', 'Async'], 'keywords' => 'rust,async,tokio',
            'languages' => ['en'], 'audiences' => [Audience::Experts],
            'blurb' => 'Futures, wakers and executors, from the inside.',
            'speakers' => [['Arjun Mehta', 'Inside an executor', 120, 'arjun.mehta@example.net', 'arjunm']],
            'agenda' => [
                ['Futures and wakers', 9, 0, 90],
                ['Building an executor', 10, 45, 120],
                ['Review', 13, 30, 30],
            ],
        ],
    ];

    // The meetups' topics, in English and Vietnamese, in the order that the editors keep them.
    private const array TOPICS = [
        'Rust' => 'Rust',
        'Laravel' => 'Laravel',
        'Frontend' => 'Giao diện',
        'PostgreSQL' => 'PostgreSQL',
        'WebAssembly' => 'WebAssembly',
        'Async' => 'Bất đồng bộ',
        'Performance' => 'Hiệu năng',
        'Operations' => 'Vận hành',
        'Accessibility' => 'Khả năng tiếp cận',
        'Community' => 'Cộng đồng',
    ];

    // By the meetup's place above, in the order that its page shows them. Nobody has described the one of the night itself yet.
    private const array PHOTOS = [
        0 => [
            'stage.jpg' => ['Lan Phan on stage', ['alt' => 'Lan Phan speaks beside a screen of slides', 'credit' => 'Chi Vo']],
            'audience.jpg' => ['A full house', []],
        ],
        1 => ['workshop.jpg' => ['Tuning at the tables', ['alt' => 'Three people tune a database on their laptops', 'credit' => 'An Pham']]],
    ];

    // Vietnam keeps no summer time.
    private const int HANOI = 7;

    private const string SLIDES = 'slides/shipping-rust.pdf';

    public function run(): void
    {
        $venues = array_map(fn (array $venue): int => Venue::query()->create([
            ...$venue,
            'website' => 'https://example.com/venues/'.Str::slug($venue['city']),
        ])->id, self::VENUES);
        $topics = [];
        foreach (self::TOPICS as $english => $vietnamese) {
            $topics[$english] = Tag::query()->create(['name' => ['en' => $english, 'vi' => $vietnamese], 'type' => 'topic']);
        }
        foreach (self::MEETUPS as $index => $meetup) {
            $created = $this->meetup($index, $meetup, $venues);
            $created->attachTags(array_map(fn (string $topic): Tag => $topics[$topic], $meetup['topics']));
            foreach (self::PHOTOS[$index] ?? [] as $file => [$name, $texts]) {
                $created->copyMedia(base_path("../../../examples/forge/media/meetups/{$file}"))->usingName($name)->withCustomProperties($texts)->toMediaCollection('photos');
            }
            if ($index === 0) {
                $this->handBack($created);
            }
        }

        // The newsroom's latest post invites its readers to the next meetup.
        $next = Meetup::query()->where('starts_at', '>=', now())->oldest('starts_at')->firstOrFail();
        $latest = Post::query()->latest()->firstOrFail();
        $latest->update([
            'content' => $latest->content."<div data-type=\"customBlock\" data-id=\"meetup-card\" data-config=\"{&quot;meetup_id&quot;:{$next->id}}\"></div>",
        ]);
    }

    /** The caretaker of The Forge Loft signs at the end of the evening. MediaSeeder puts the picture on its disk. */
    private function handBack(Meetup $meetup): void
    {
        Signed::query()->create([
            'record_type' => $meetup->getMorphClass(),
            'record_id' => $meetup->id,
            'name' => 'room_return',
            'signer' => 'Quang Dinh',
            'method' => SigningMethod::Drawn,
            'statement' => 'The room was returned in good order.',
            'disk' => 'local',
            'path' => 'signatures/quang-dinh.png',
            'collected_by' => $this->member('moderator@example.com')->id,
            'signed_at' => $meetup->ends_at,
        ]);
    }

    /**
     * @param  value-of<self::MEETUPS>  $meetup
     * @param  list<int>  $venues
     */
    private function meetup(int $index, array $meetup, array $venues): Meetup
    {
        [, $hour, $minute] = $meetup['agenda'][0];
        $startsAt = $this->at($meetup['days'], $hour - self::HANOI, $minute);
        $isOnline = $meetup['venue'] === null;
        $created = Meetup::query()->create([
            'venue_id' => $isOnline ? null : $venues[$meetup['venue']],
            'title' => $meetup['title'],
            'kind' => $meetup['kind'],
            'level' => $meetup['level'],
            'starts_at' => $startsAt,
            'ends_at' => $startsAt->copy()->addHours(3),
            'registration_closes_at' => $startsAt->copy()->subDay(),
            'online' => $isOnline,
            'stream_url' => $isOnline ? 'https://example.com/?live=admin-panels' : null,
            'stream_key' => $isOnline ? 'live_forge_2f9c41' : null,
            'capacity' => $meetup['capacity'],
            'reserved_seats' => $meetup['reserved_seats'],
            'paid' => $meetup['price'] !== null,
            'price' => $meetup['price'],
            'hashtags' => array_map(Str::lower(...), $meetup['topics']),
            'keywords' => $meetup['keywords'],
            'languages' => $meetup['languages'],
            'audiences' => $meetup['audiences'],
            'description' => ['type' => 'doc', 'content' => [['type' => 'paragraph', 'content' => [['type' => 'text', 'text' => $meetup['blurb']]]]]],
            'slides' => $index === 0 ? [self::SLIDES] : [],
            'slide_names' => $index === 0 ? [self::SLIDES => 'Shipping Rust - Rust in production.pdf'] : (object) [],
            'speakers' => array_map(fn (array $speaker): array => [
                'name' => $speaker[0],
                'topic' => $speaker[1],
                'minutes' => $speaker[2],
                'email' => $speaker[3],
                'keynote' => $speaker[3] !== null,
                'github' => $speaker[4],
                'headshot' => null,
            ], $meetup['speakers']),
            'created_at' => $this->at(min($meetup['days'], 0) - 45, 2),
        ]);

        // A past meetup's speakers all confirmed, and the first two of one to come.
        foreach ($meetup['agenda'] as $at => [$title, $hour, $minute, $minutes]) {
            $created->agendaItems()->create([
                'title' => $title,
                'starts_at' => sprintf('%02d:%02d:00', $hour, $minute),
                'minutes' => $minutes,
                'position' => $at + 1,
                'confirmed' => $meetup['days'] < 0 || $at < 2,
            ]);
        }

        return $created;
    }
}
