<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\TestCase;
use Illuminate\Translation\ArrayLoader;

uses(TestCase::class);

/**
 * The labels of a resource of posts that declares some of them.
 *
 * @param  array<string, string>  $declares
 * @return array{modelLabel: string, pluralModelLabel: string, navigationLabel: string}
 */
function labelsOf(array $declares): array
{
    $resource = new class($declares) extends Resource
    {
        protected string $model = Post::class;

        /** @param array<string, string> $declares */
        public function __construct(private readonly array $declares) {}

        public function modelLabel(): string
        {
            return $this->declares[__FUNCTION__] ?? parent::modelLabel();
        }

        public function pluralModelLabel(): string
        {
            return $this->declares[__FUNCTION__] ?? parent::pluralModelLabel();
        }

        public function navigationLabel(): string
        {
            return $this->declares[__FUNCTION__] ?? parent::navigationLabel();
        }

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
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
