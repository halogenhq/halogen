<?php

declare(strict_types=1);

use Halogen\Action\Definition;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Action\RowPatch;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\Declarations;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\InvalidDeclarations;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Admin;
use Halogen\Tests\Fixtures\Desk;
use Halogen\Tests\Fixtures\Faults;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Member;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\TestCase;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;

uses(TestCase::class);

/**
 * @param  Closure(Declarations): void  $check
 * @return list<string>
 */
function problems(Closure $check): array
{
    try {
        $check(app(Declarations::class));
    } catch (InvalidDeclarations $invalid) {
        return array_map(
            fn (string $problem) => str_replace(['Halogen\Tests\Fixtures\Models\\', 'Halogen\Tests\Fixtures\Policies\\', Faults\PostResource::class.'::'], '', $problem),
            $invalid->problems,
        );
    }

    return [];
}

it('passes a resource whose columns the models and the tables hold', function () {
    expect(problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Admin\PostResource, new Admin\UserResource])))->toBe([]);
});

it('lists every problem that the models show in PHP, with no query', function () {
    DB::enableQueryLog();

    expect(problems(fn (Declarations $declarations) => $declarations->check([new Faults\PostResource])))->toBe([
        'form(): TextInput [settings] takes text or a number, and the column holds JSON.',
        'form(): Select [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'form(): Select [author.nmae]: the panel has no resource of User, whose query and policy say which records it offers.',
        'table(): TextColumn [writer.name]: Post declares no relation writer(). A relation is a method with its return type, such as BelongsTo.',
        'table(): TextColumn [fee] asks for the ability [viewFees], which PostPolicy lacks.',
        'table(): IconColumn [published_at] takes a boolean, and the column holds a date.',
        "table(): TextColumn [comments.body] can't be sortable(), since comments() is a HasMany.",
        'table(): SelectFilter [title] needs a column that the model casts to a backed enum.',
        'table(): SelectFilter [title] has no options.',
        'table(): SelectFilter [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'table(): SelectFilter [author.password]: the panel has no resource of User, whose query and policy say which records it offers.',
        'table(): SelectFilter [author.password] would tell what User hides.',
        "table(): SelectFilter [author.password] can't have an emptyOption() with multiple().",
        'table(): SelectFilter [status] offers no live for its default().',
        'table(): two filters are [title]. Give one a name() of its own.',
        'table(): two filters are [heading]. Give one a name() of its own.',
    ])->and(DB::getQueryLog())->toBe([]);
});

it('lists the columns that the tables lack too', function () {
    expect(problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Faults\PostResource])))->toBe([
        'version(): [title] takes a number, and the column holds text.',
        'form(): TextInput [titel]: the table [posts] has no column [titel].',
        'form(): TextInput [settings] takes text or a number, and the column holds JSON.',
        'form(): Toggle [title] takes a boolean, and the column holds text.',
        'form(): Select [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'form(): Select [author.nmae]: the panel has no resource of User, whose query and policy say which records it offers.',
        'form(): Select [author.nmae]: the table [users] has no column [nmae].',
        'form(): TextInput [exists]: the table [posts] has no column [exists].',
        'form(): TextInput [sub_title]: the table [posts] has no column [sub_title].',
        'table(): TextColumn [comments_count]: the table [posts] has no column [comments_count].',
        'table(): TextColumn [writer.name]: Post declares no relation writer(). A relation is a method with its return type, such as BelongsTo.',
        'table(): TextColumn [fee] asks for the ability [viewFees], which PostPolicy lacks.',
        'table(): IconColumn [published_at] takes a boolean, and the column holds a date.',
        "table(): TextColumn [comments.body] can't be sortable(), since comments() is a HasMany.",
        'table(): TernaryFilter [title] takes a boolean, and the column holds text.',
        'table(): SelectFilter [title] needs a column that the model casts to a backed enum.',
        'table(): SelectFilter [title] has no options.',
        'table(): SelectFilter [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'table(): SelectFilter [author.password]: the panel has no resource of User, whose query and policy say which records it offers.',
        'table(): SelectFilter [author.password] would tell what User hides.',
        "table(): SelectFilter [author.password] can't have an emptyOption() with multiple().",
        'table(): SelectFilter [status] offers no live for its default().',
        'table(): two filters are [title]. Give one a name() of its own.',
        'table(): two filters are [heading]. Give one a name() of its own.',
        'table(): defaultSort() [rank]: the table [posts] has no column [rank].',
    ]);
});

it('lists what contradicts in a list', function () {
    $of = Faults\ArchiveResource::class.'::';
    expect(array_map(fn (string $problem): string => str_replace($of, '', $problem), problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Faults\ArchiveResource]))))->toBe([
        'table(): TextColumn [settings] takes text or a number or a boolean or a date, and the column holds JSON.',
        'table(): TextColumn [title] takes JSON, and the column holds text.',
        'table(): TextColumn [title] has a sortableBy() or a searchableBy(), which only a computed column takes.',
        'table(): TextColumn [title] has openUrlInNewTab() without a URL: call urlUsing().',
        'table(): TextColumn [title]: description() [summary]: the table [posts] has no column [summary].',
        'table(): TextColumn [author_sum_name] takes a number, and the column holds text.',
        "table(): TextColumn [author_sum_name] can't be sortable(). Of what the database computes, a list sorts by a count alone.",
        'table(): TextColumn [author_avg_password] takes a number, and the column holds text.',
        'table(): TextColumn [author_avg_password] would tell what User hides.',
        "table(): TextColumn [author_avg_password] can't be searchable(), since the database computes it.",
        "table(): TextColumn [byline] can't be sortable(), since PHP computes it. Name the columns that order it with sortableBy().",
        "table(): TextColumn [byline] can't be searchable(), since PHP computes it. Name the columns to look in with searchableBy().",
        "table(): TextColumn [byline]: sortableBy() [comments.id] can't order the list, since comments() is a HasMany.",
        'table(): TextColumn [byline]: searchableBy() [author.password] would tell what User hides.',
        "table(): IconColumn [comments_exists] can't be sortable(). Of what the database computes, a list sorts by a count alone.",
        'table(): ImageColumn [fee] takes text or JSON, and the column holds a number.',
        'table(): ImageColumn [fee] has images without a text: call alt(), or decorative() where the row says what they show.',
        'table(): ImageColumn [id] takes JSON, and the column holds a number.',
        'table(): ImageColumn [id] has images with a text that are decorative() too. Keep one.',
        'table(): ImageColumn [id] has a limit() of no images.',
        'table(): DateFilter [title] takes a date, and the column holds text.',
        'table(): QueryFilter [mine] has no query to keep: call queryUsing().',
        'table(): TernaryFilter [long] has no query to keep: call queryUsing().',
        'table(): TernaryFilter [featured] keeps a column, so its queryUsing() never runs. Make it with query().',
        'table(): SelectFilter [section] has no query to keep: call queryUsing().',
        'table(): SelectFilter [section] needs both searchResultsUsing() and optionLabelsUsing().',
        "table(): SelectFilter [section] can't have an emptyOption(), which keeps the records whose column holds nothing.",
        'table(): SelectFilter [status] has no options.',
        'table(): SelectFilter [status] keeps a column, so its queryUsing() never runs. Make it with query().',
        'table(): SelectFilter [status] needs both searchResultsUsing() and optionLabelsUsing().',
        'table(): two columns are [byline].',
        'table(): paginated() needs a size of one record at least.',
        'table(): a page of 5000 records is more than the 1000 that a selection takes. Lower it, or raise maxSelectableRecords().',
        'table(): defaultPaginationPageOption() [25] is none of the page sizes.',
        'table(): poll() needs a second at least.',
        'table(): two tabs have one name.',
        'table(): defaultTab() [drafts] is none of the tabs.',
        'table(): searchable() [author.nickname]: the table [users] has no column [nickname].',
        'table(): searchable() [author.password] would tell what User hides.',
        'table(): the tab [live] [stage]: the table [posts] has no column [stage].',
        "table(): [author_sum_name] can't sort a list that pages by cursor, which orders by its own columns and those of a BelongsTo.",
        "table(): [comments_count] can't sort a list that pages by cursor, which orders by its own columns and those of a BelongsTo.",
        "table(): [comments_exists] can't sort a list that pages by cursor, which orders by its own columns and those of a BelongsTo.",
        "table(): [published_at] may hold null, which a list that pages by cursor can't sort by.",
    ]);
});

it('reports a relation given for a column, and a column of another model', function () {
    $relation = new /** @extends Halogen\Resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([TextInput::make($post->author)]); // @phpstan-ignore argument.type
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
    };
    $other = new /** @extends Halogen\Resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([TextInput::make((new Columns(User::class))->name)]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
    };

    $problems = problems(fn (Declarations $declarations) => $declarations->check([$relation, $other]));

    expect($problems)->toHaveCount(2)
        ->and($problems[0])->toContain('must be of type Halogen\Eloquent\Column, Halogen\Eloquent\Relation given')
        ->and($problems[1])->toEndWith("TextInput [name] names a column of User, but the resource's model is Post.");
});

it('reports a model without a policy, and a policy that leaves out what the pages ask for', function () {
    $comments = new /** @extends Halogen\Resource<Comment> */ class extends Resource
    {
        protected string $model = Comment::class;

        public function form(Columns $comment): Form
        {
            return Form::make([]);
        }

        public function table(Columns $comment): Table
        {
            return Table::make([]);
        }
    };
    $check = fn (): array => problems(fn (Declarations $declarations) => $declarations->check([$comments]));
    expect($check())->toHaveCount(1)->and($check()[0])->toEndWith('Comment has no policy, so the panel lets nobody reach it.');

    // Laravel doesn't ask `before()` for an ability that the policy lacks.
    Gate::policy(Comment::class, (new class
    {
        public function before(User $user): bool
        {
            return true;
        }

        public function viewAny(User $user): bool
        {
            return true;
        }
    })::class);
    expect($check())->toHaveCount(1)->and($check()[0])->toEndWith('lacks create(), update(), delete().');
});

it('reports what a field asks for that its column cannot give', function () {
    $members = new /** @extends Halogen\Resource<Member> */ class extends Resource
    {
        protected string $model = Member::class;

        public function form(Columns $member): Form
        {
            return Form::make([
                TextInput::make($member->handle)->maxValue(5),
                TextInput::make($member->age)->maxLength(5),
                TextInput::make($member->note)->password()->requiredOn(Operation::Create),
                TextInput::make($member->password)->password(),
                TextInput::make($member->plan)->revealable()->nullable(),
                Toggle::make($member->agreed)->accepted()->declined(),
                DateTimePicker::make($member->joined_at)->timezone('Mars/Olympus'),
                DateTimePicker::make($member->born_on)->timezone('Asia/Tokyo'),
            ]);
        }

        public function table(Columns $member): Table
        {
            return Table::make([]);
        }
    };

    expect(array_map(fn (string $problem): string => substr($problem, (int) strpos($problem, 'form(): ')), problems(fn (Declarations $declarations) => $declarations->checkWithSchema([$members]))))->toBe([
        "form(): TextInput [handle] is text, which `minValue()`, `maxValue()` and `step()` can't bound: use `maxLength()`, or make it `numeric()`.",
        "form(): TextInput [age] is a number, which `maxLength()` can't bound: use `maxValue()`.",
        "form(): TextInput [note] would store a password as the user types it: cast it to 'hashed' in the model.",
        'form(): TextInput [password] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.',
        "form(): TextInput [plan] reveals a password that it doesn't mask: call `password()` too.",
        'form(): TextInput [plan] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.',
        'form(): Toggle [agreed] asks for both on and off: keep `accepted()` or `declined()`.',
        "form(): DateTimePicker [joined_at] has the time zone [Mars/Olympus], which isn't in the IANA database.",
        'form(): DateTimePicker [born_on] picks a date alone, which no time zone shifts: drop `timezone()`.',
    ]);
});

it('refuses a template whose fields and braces do not match', function (string $template, string $message) {
    $member = new Columns(Member::class);

    expect(fn () => TextInput::make($member->note)->deriveFromTemplate($template, $member->handle))->toThrow(InvalidArgumentException::class, $message);
})->with([
    ['{} {}', 'more `{}` than fields'],
    ['none', 'a `{}` for each'],
    ['{handle}', 'a lone `{`'],
]);

it('lists what keeps an action from its place or from a run', function () {
    $resource = new class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([])->recordActions([
                Desk\Publish::class,
                Desk\Publish::using(fn (Definition $action): Definition => $action->label('Again')),
                Desk\Retitle::using(fn (Definition $action): Definition => $action->keyBindings(KeyBinding::make(Key::K)->primary(), KeyBinding::make(Key::P)->primary()->shift(), KeyBinding::make(Key::Enter))),
                Desk\Assign::using(fn (Definition $action): Definition => $action->schema(Desk\AssignInput::class, fn (Columns $input): array => [
                    TextInput::make($input->token)->unique(),
                    TextInput::make($input->fee)->visibleFor('viewFee'),
                ])->accessSelectedRecords(Desk\AssignInput::class, fn (Columns $input): Column => $input->token)),
                Desk\Export::using(fn (Definition $action): Definition => $action->atomic()),
                Faults\Publish::using(fn (Definition $action): Definition => $action->name('wrong')),
                UrlAction::make('Read'),
                DeleteBulkAction::make(),
            ])->toolbarActions([
                Desk\PublishSelected::using(fn (Definition $action): Definition => $action->downloads()->keyBindings(KeyBinding::make(Key::A))->modalHeadingUsing(fn (): string => 'Publish')->optimisticUsing(fn (): RowPatch => RowPatch::make())),
                UrlAction::make('Guide')->url('/guide'),
            ]);
        }

        public function indexHeaderActions(): array
        {
            return [
                Desk\SyncFeed::using(fn (Definition $action): Definition => $action->visibleUsing(fn (Post $post): bool => true)->requiresVersion()),
                UrlAction::make('Mine')->url('/mine')->visibleFor('update'),
                UrlAction::make('Theirs')->url('/theirs')->visibleFor('nope'),
            ];
        }
    };
    $found = array_map(
        fn (string $problem): string => (string) preg_replace('/^.*?(?:::|: )/', '', str_replace(['Halogen\Tests\Fixtures\Desk\\', $resource::class], ['', 'It'], $problem)),
        problems(fn (Declarations $declarations) => $declarations->check([$resource, new Admin\UserResource])),
    );

    expect($found)->toBe([
        'table() recordActions: two actions are [publish]. Give one a name() of its own.',
        "table() recordActions: [assign] has the field [token], which can't be unique(): the action may write anything.",
        'table() recordActions: [assign] AssignInput takes the ticked rows as $token, which needs to be an array.',
        'table() recordActions: [assign] [token] takes the ticked rows: remove its field from the modal.',
        'table() recordActions: [assign] AssignInput takes a $author_id, and the modal has no field of it. Let it be null, or give it a default.',
        'table() recordActions: [assign]: TextInput [fee] runs on no record, and PostPolicy::viewFee() takes one.',
        "table() recordActions: [export] can't be atomic(): it runs once.",
        'table() recordActions: [wrong] has the footer action [assign], which needs to implement FooterAction.',
        'table() recordActions: [wrong] [titel] has no parameter of the constructor of PublishInput.',
        'table() recordActions: [wrong]: Toggle [title] takes a boolean, and the input holds text.',
        'table() recordActions: [read] has no URL: name it with url() or urlUsing().',
        "table() recordActions: [delete] can't run there: it runs on the selected records, so place it in the toolbar.",
        "table() toolbarActions: [publish-selected] can't download a file: one record's action alone can.",
        'table() toolbarActions: [publish-selected] reads its modal from one record, and runs on none, or on many.',
        "table() toolbarActions: [publish-selected] patches each row by its record with optimisticUsing(), which a bulk action can't: call optimistic().",
        "table() toolbarActions: [guide] can't run there: it runs on no selection, so place it on the rows or in a page's header.",
        'indexHeaderActions(): [sync-feed] runs on no record, and its closure takes one.',
        'indexHeaderActions(): [sync-feed] has requiresVersion(), and runs on no record.',
        'indexHeaderActions(): [mine] runs on no record, and PostPolicy::update() takes one.',
        'indexHeaderActions(): [theirs] asks for the ability [nope], which PostPolicy lacks.',
        "the list's [retitle] binds mod+k, which opens the command palette. Give it another key.",
        "the list's [retitle] binds mod+shift+p, which runs [publish]. Give it another key.",
        "the list's [retitle] binds enter, which presses the focused button. Give it another key.",
        "the toolbar's [publish-selected] has a key binding, which runs nothing on a selection. Remove it.",
    ]);
});

it('refuses an action of a page that a simple resource lacks', function () {
    $resource = new class extends Resource
    {
        protected string $model = Post::class;

        public function isSimple(): bool
        {
            return true;
        }

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([])->recordActions([ViewAction::make()]);
        }

        public function editHeaderActions(Columns $post): array
        {
            return [];
        }
    };

    expect(array_map(fn (string $problem): string => str_replace($resource::class, 'It', $problem), problems(fn (Declarations $declarations) => $declarations->check([$resource]))))->toBe([
        'It::table() recordActions: [view] opens a page that a simple resource hasn\'t. Call inModal().',
        'It::editHeaderActions(): a simple resource has no such page. Place its actions on the table or in indexHeaderActions().',
    ]);
});
