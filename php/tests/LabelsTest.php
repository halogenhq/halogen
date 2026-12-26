<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\I18n\Catalogs;
use Halogen\Resource;
use Halogen\Support\Name;
use Halogen\Table\Table;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\TestCase;
use Illuminate\Translation\ArrayLoader;

uses(TestCase::class);

/** @extends Halogen\Resource<Post> */
abstract class PostsResource extends Resource
{
    protected string $model = Post::class;

    /** @param array<string, string> $declares */
    public function __construct(protected readonly array $declares) {}

    public function form(Columns $post): Form
    {
        return Form::make([]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([]);
    }
}

trait OwnModelLabel
{
    public function modelLabel(): string
    {
        return $this->declares[__FUNCTION__];
    }
}

trait OwnPluralModelLabel
{
    public function pluralModelLabel(): string
    {
        return $this->declares[__FUNCTION__];
    }
}

trait OwnNavigationLabel
{
    public function navigationLabel(): string
    {
        return $this->declares[__FUNCTION__];
    }
}

/**
 * The labels of a resource of posts that declares some of them.
 *
 * @param  array<string, string>  $declares
 * @return array{modelLabel: string, pluralModelLabel: string, navigationLabel: string}
 */
function labelsOf(array $declares): array
{
    $resource = match (array_keys($declares)) {
        ['modelLabel'] => new class($declares) extends PostsResource
        {
            use OwnModelLabel;
        },
        ['pluralModelLabel'] => new class($declares) extends PostsResource
        {
            use OwnPluralModelLabel;
        },
        ['navigationLabel'] => new class($declares) extends PostsResource
        {
            use OwnNavigationLabel;
        },
        ['modelLabel', 'pluralModelLabel'] => new class($declares) extends PostsResource
        {
            use OwnModelLabel, OwnPluralModelLabel;
        },
        ['modelLabel', 'navigationLabel'] => new class($declares) extends PostsResource
        {
            use OwnModelLabel, OwnNavigationLabel;
        },
        default => new class($declares) extends PostsResource {},
    };

    return ['modelLabel' => $resource->modelLabel(), 'pluralModelLabel' => $resource->pluralModelLabel(), 'navigationLabel' => $resource->navigationLabel()];
}

it('names a resource after the labels that it declares', function () {
    /** @var array{declared: non-empty-list<array{declares: array<string, string>}>} $vectors */
    $vectors = json_decode((string) file_get_contents(Contract::root().'/conformance/vectors/names.json'), true, flags: JSON_THROW_ON_ERROR);

    foreach ($vectors['declared'] as $case) {
        expect(['declares' => $case['declares'], ...labelsOf($case['declares'])])->toBe($case);
    }
});

it('reads its own words in the language of the request, and derives no English plural of a label in another', function () {
    $loader = new ArrayLoader;
    $loader->addMessages('vi', '*', ['post' => 'bài viết', 'posts' => 'các bài viết', 'Posts' => 'Bài viết'], '*');
    app()->instance('translation.loader', $loader);
    app()->setLocale('vi');

    expect(array_values(labelsOf([])))->toBe(['bài viết', 'các bài viết', 'Bài viết'])
        ->and(array_values(labelsOf(['modelLabel' => 'bài báo'])))->toBe(['bài báo', 'bài báo', 'Bài báo']);
});

it('looks up no word that the panel never shows', function () {
    $missing = [];
    app(Catalogs::class)->onMissing(function (string $text) use (&$missing): void {
        $missing[] = $text;
    });

    labelsOf(['pluralModelLabel' => 'articles']);
    expect($missing)->toBe(['post']);
    labelsOf(['modelLabel' => 'article']);
    expect($missing)->toBe(['post']);
});

it('writes a letter with a capital of its own as Unicode does', function () {
    expect(Name::capitalized("ßeta ǆungla o'neil"))->toBe("Sseta ǅungla O'neil");
});
