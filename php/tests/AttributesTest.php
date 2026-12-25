<?php

declare(strict_types=1);

use Halogen\Action\Input;
use Halogen\Attributes\AttributeProblems;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Cluster;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\HasLabel;
use Halogen\Http\PageResource;
use Halogen\Http\Pages\ReadRecordPage;
use Halogen\Navigation\NavigationGroup;
use Halogen\RecordPage;
use Halogen\Resource;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Academy\OutlinePage;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\TestCase;
use Illuminate\Database\Eloquent\Model;

uses(TestCase::class);

enum Section: string implements HasLabel
{
    case Newsroom = 'news';

    public function label(): string
    {
        return 'The newsroom';
    }
}

enum Floor
{
    case FrontDesk;
}

/** @extends Halogen\Resource<Post> */
#[Navigation(icon: Icon::Newspaper, group: Section::Newsroom, sort: 1)]
#[Slug('stories')]
class SetApartResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([]);
    }
}

final class InheritedShelf extends SetApartResource {}

#[Navigation(icon: Icon::Archive)]
final class ArchivedShelf extends SetApartResource {}

class SortedShelf extends SetApartResource
{
    public function navigationSort(): int
    {
        return 7;
    }
}

#[Navigation(icon: Icon::Archive, sort: 3)]
#[Slug('late')]
final class LateShelf extends SortedShelf {}

#[Navigation(sort: 7)]
final class SameShelf extends SortedShelf {}

#[Navigation(group: Floor::FrontDesk)]
trait AtTheDesk {}

final class DeskCluster extends Cluster
{
    use AtTheDesk;
}

#[Navigation(icon: Icon::Archive, group: 'Files')]
final class FiledOutline extends OutlinePage {}

/** @return array{string, Icon|CustomIcon|null, UnitEnum|string|null, int|null} */
function placeOf(SetApartResource $resource): array
{
    return [$resource->slug(), $resource->navigationIcon(), $resource->navigationGroup(), $resource->navigationSort()];
}

it('reads the place of a class from its attributes, its parent\'s or its trait\'s', function () {
    expect(placeOf(new SetApartResource))->toBe(['stories', Icon::Newspaper, Section::Newsroom, 1])
        ->and(placeOf(new InheritedShelf))->toBe(['stories', Icon::Newspaper, Section::Newsroom, 1])
        ->and(placeOf(new ArchivedShelf))->toBe(['stories', Icon::Archive, null, null])
        ->and((new DeskCluster)->navigationGroup())->toBe(Floor::FrontDesk)
        ->and((new DeskCluster)->slug())->toBe('desk');
});

it('takes a method over an attribute', function () {
    expect(placeOf(new SortedShelf))->toBe(['stories', Icon::Newspaper, Section::Newsroom, 7]);
});

it('names a group by the label of its case', function () {
    expect(array_map(NavigationGroup::labelOf(...), [Section::Newsroom, Floor::FrontDesk, 'Sales']))->toBe(['The newsroom', 'Front desk', 'Sales']);
});

it('refuses an attribute that a parent\'s method answers for', function () {
    /** @var RecordPage<Model, Input> $page */
    $page = app()->make(FiledOutline::class);

    expect(AttributeProblems::of([SetApartResource::class => new SetApartResource, SortedShelf::class => new SortedShelf, SameShelf::class => new SameShelf]))->toBe([])
        ->and(AttributeProblems::of([LateShelf::class => new LateShelf]))->toBe([
            'LateShelf has `#[Navigation]`, and SortedShelf::navigationSort() answers in its place: override navigationSort() instead.',
        ])
        ->and(AttributeProblems::of([new PageResource(new ReadRecordPage($page))]))->toBe([
            'FiledOutline is a page of a record, which has no group and no sort: leave `#[Navigation]` its icon alone.',
        ]);
});
