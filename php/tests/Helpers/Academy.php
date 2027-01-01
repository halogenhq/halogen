<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Eloquent\Columns;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Academy\Course;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\Exercise;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

/** Signs a user of both publications in, on the page of the first. */
function academy(string $role = 'editor'): Publication
{
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    $editor->update(['role' => $role]);
    actingAs($editor);

    return $forge;
}

/** @param array<string, mixed> $attributes */
function course(Publication $publication, string $title = 'Rust', array $attributes = []): Course
{
    return Course::query()->create(['publication_id' => $publication->id, 'title' => $title, ...$attributes]);
}

/** @return array<string, mixed> */
function courses(string $query = ''): array
{
    return wire(propsOf(get("/academy/forge/courses{$query}"), 'ResourcesIndexProps'));
}

function trashed(Publication $publication, string $title = 'Rust'): Course
{
    $course = course($publication, $title);
    $course->delete();

    return $course;
}

/** @return list<string> */
function coursesOf(string $query = ''): array
{
    /** @var list<string> */
    return data_get(courses($query), 'records.data.*.title');
}

/** @param Closure(Columns<Course>): Table $table */
function tableOfCourses(Closure $table): void
{
    CourseResource::$table = $table;
}

/** @param array<string, mixed> $attributes */
function lesson(Course $course, string $slug = 'intro', array $attributes = []): Lesson
{
    return Lesson::query()->create(['course_id' => $course->id, 'slug' => $slug, 'title' => ucfirst($slug), ...$attributes]);
}

function exercise(Course $course, bool $isInTrash = false): Exercise
{
    $exercise = Exercise::query()->create(['course_id' => $course->id, 'title' => 'Scales']);
    if ($isInTrash) {
        $exercise->delete();
    }

    return $exercise;
}

function become(string $role): void
{
    DB::table('users')->update(['role' => $role]);
    app('auth')->guard()->user()?->refresh();
}

/**
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function teach(string $path, array $input = [], string $method = 'post', string $version = '*'): TestResponse
{
    return from('/academy/forge/courses')->json($method, "/academy/forge/{$path}", $input, ['Accept' => 'text/html', 'X-Inertia' => 'true', 'X-Inertia-Version' => version('academy'), 'If-Match' => $version]);
}

/** @return list<array{string, string|null, string|null}> The event, the resource and the record's key of each entry. */
function writes(): array
{
    return array_values(ActivityLogEntry::query()->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->resource, $entry->record_key])->all());
}

/**
 * Two records of the publication, of the values that every other publication's have too, and what both belong to.
 *
 * @return array{list<int>, Issue|Tag}
 */
function written(string $slug, Publication $publication, Editor $author): array
{
    if ($slug === 'tags') {
        $parent = Tag::query()->create(['publication_id' => $publication->id, 'name' => 'Languages']);
        $tags = array_map(fn (string $name): Tag => Tag::query()->create(['publication_id' => $publication->id, 'parent_id' => $parent->id, 'name' => $name, 'featured' => true]), ['Rust one', 'Rust two']);

        return [array_map(fn (Tag $tag): int => $tag->id, $tags), $parent];
    }
    $issue = issue($publication, 'Spring');
    $articles = array_map(fn (string $title): Article => Article::query()->create([
        'issue_id' => $issue->id, 'author_id' => $author->id, 'title' => $title, 'featured' => true, 'printed_at' => now(),
    ]), ['Rust one', 'Rust two']);

    return [array_map(fn (Article $article): int => $article->id, $articles), $issue];
}
