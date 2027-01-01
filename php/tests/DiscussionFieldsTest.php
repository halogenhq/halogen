<?php

declare(strict_types=1);

use Halogen\Ai\AiAccess;
use Halogen\Assistant\Assistant;
use Halogen\Collaboration\CollaborationProblems;
use Halogen\Discussions\DiscussionFields;
use Halogen\Discussions\Messages;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\RichEditor;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Panel;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\AskingTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Bureau\Dispatch;
use Halogen\Transfers\PanelSession;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Schema;

use function Halogen\Form\field;

uses(AskingTestCase::class);

/** @extends Halogen\Resource<Dispatch> */
class NotedResource extends Resource
{
    protected string $model = Dispatch::class;

    public static bool $discusses = true;

    /** @var (Closure(Columns<Dispatch>): AiAccess)|null */
    public static ?Closure $ai = null;

    /** @var (Closure(Columns<Dispatch>): Form)|null */
    public static ?Closure $form = null;

    /** @var (Closure(Columns<Dispatch>): Infolist)|null */
    public static ?Closure $infolist = null;

    public function hasDiscussions(): bool
    {
        return self::$discusses;
    }

    public function ai(Columns $dispatch): AiAccess
    {
        return self::$ai === null ? AiAccess::none() : (self::$ai)($dispatch);
    }

    public function form(Columns $dispatch): Form
    {
        return self::$form === null ? Form::make([TextInput::make($dispatch->headline), RichEditor::make($dispatch->memo)]) : (self::$form)($dispatch);
    }

    public function table(Columns $dispatch): Table
    {
        return Table::make([TextColumn::make($dispatch->headline)]);
    }

    public function infolist(Columns $dispatch): ?Infolist
    {
        return self::$infolist === null ? null : (self::$infolist)($dispatch);
    }
}

afterEach(function () {
    [NotedResource::$discusses, NotedResource::$ai, NotedResource::$form, NotedResource::$infolist] = [true, null, null, null];
});

/**
 * @param  (Closure(Columns<Dispatch>): AiAccess)|null  $ai
 * @param  (Closure(Columns<Dispatch>): Form)|null  $form
 * @param  (Closure(Columns<Dispatch>): Infolist)|null  $infolist
 * @return Closure(): void
 */
function noted(?Closure $ai, ?Closure $form = null, ?Closure $infolist = null, bool $discusses = true): Closure
{
    return function () use ($ai, $form, $infolist, $discusses): void {
        [NotedResource::$ai, NotedResource::$form, NotedResource::$infolist, NotedResource::$discusses] = [$ai, $form, $infolist, $discusses];
    };
}

/** @return list<string> */
function namingProblems(bool $hasAssistant = true): array
{
    $panel = Panel::make('noted')->renderer(PlainRenderer::class)->accessFor('open-admin')->databaseNotifications()->discussions()->resources([NotedResource::class]);
    $definition = ($hasAssistant ? $panel->assistant(Assistant::make()) : $panel)->definition();

    return CollaborationProblems::of($definition, PanelResources::build($definition, app()));
}

it('takes the columns that every reader sees, and none', function (Closure $arrange) {
    $arrange();

    expect(namingProblems())->toBe([]);
})->with([
    'columns' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline, $dispatch->memo]))],
    'an empty list' => [noted(fn (): AiAccess => AiAccess::none()->discussionFields([]))],
]);

it('refuses what would show a reader what they may not see', function (Closure $arrange, string $problem) {
    $arrange();

    expect(namingProblems())->toBe(['NotedResource '.$problem]);
})->with([
    'no discussion' => [noted(fn (): AiAccess => AiAccess::none()->discussionFields([]), discusses: false), 'lets people ask the assistant in a discussion that no record has: return true from hasDiscussions(), or drop discussionFields().'],
    'a field on no page' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->status])), 'names [status] in discussionFields(), and the View page doesn\'t show it to those who read the discussion there.'],
    'a field of the form alone' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), infolist: fn (Columns $dispatch): Infolist => Infolist::make([TextEntry::make($dispatch->status)])), 'names [headline] in discussionFields(), and the View page doesn\'t show it to those who read the discussion there.'],
    'an entry of the View page alone' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->status]), infolist: fn (Columns $dispatch): Infolist => Infolist::make([TextEntry::make($dispatch->status)])), 'names [status] in discussionFields(), and the form doesn\'t show it to those who read the discussion there.'],
    'a field that an edit hides' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), fn (Columns $dispatch): Form => Form::make([TextInput::make($dispatch->headline)->hiddenOn(Operation::Edit)])), 'names [headline] in discussionFields(), and the form doesn\'t show it to those who read the discussion there.'],
    'a withheld field' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->withoutFields([$dispatch->headline])->discussionFields([$dispatch->headline])), 'names [headline] in discussionFields() and in withoutFields(): keep one of the two.'],
    'a file' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), fn (Columns $dispatch): Form => Form::make([FileUpload::make($dispatch->headline)])), 'names [headline] in discussionFields(), which takes no file, no password and no related record.'],
    'a password' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), fn (Columns $dispatch): Form => Form::make([TextInput::make($dispatch->headline)->password()])), 'names [headline] in discussionFields(), which takes no file, no password and no related record.'],
    'a related column' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->publication->name])), 'names [name] in discussionFields(), which takes the columns of the record itself.'], // @phpstan-ignore argument.type
]);

it('refuses a field that a rule hides from some', function (Closure $arrange) {
    $arrange();

    expect(namingProblems())->toBe(['NotedResource names [headline] in discussionFields(), and a rule hides it from some of those who read the discussion: drop the rule, or the name.']);
})->with([
    'visibleFor' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), fn (Columns $dispatch): Form => Form::make([TextInput::make($dispatch->headline)->visibleFor('read-wire')]))],
    'visibleWhen' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), fn (Columns $dispatch): Form => Form::make([TextInput::make($dispatch->headline)->visibleWhen(field($dispatch->status)->eq('draft')), TextInput::make($dispatch->status)]))],
    'hiddenWhen' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), fn (Columns $dispatch): Form => Form::make([TextInput::make($dispatch->headline)->hiddenWhen(field($dispatch->status)->eq('draft')), TextInput::make($dispatch->status)]))],
    'a section with visibleFor' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), fn (Columns $dispatch): Form => Form::make([Section::make('Desk')->schema([TextInput::make($dispatch->headline)])->visibleFor('read-wire')]))],
    'a section with hiddenWhen' => [noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]), fn (Columns $dispatch): Form => Form::make([TextInput::make($dispatch->status), Section::make('Desk')->schema([TextInput::make($dispatch->headline)])->hiddenWhen(field($dispatch->status)->eq('draft'))]))],
]);

// Nobody has signed in when the panel checks its builders, so a branch on the user reads as a guest's.
it('checks what a builder that asks who reads gives a guest', function (Closure $shows, array $problems) {
    noted(
        fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline]),
        fn (Columns $dispatch): Form => Form::make($shows(Auth::check()) ? [TextInput::make($dispatch->headline)] : [TextInput::make($dispatch->status)]),
    )();

    expect(namingProblems())->toBe($problems);
})->with([
    'shown to some alone' => [fn (bool $isSignedIn): bool => $isSignedIn, ['NotedResource names [headline] in discussionFields(), and the View page doesn\'t show it to those who read the discussion there.']],
    'hidden from some, which passes' => [fn (bool $isSignedIn): bool => ! $isSignedIn, []],
]);

it('refuses to ask an assistant that the panel lacks', function () {
    noted(fn (): AiAccess => AiAccess::none()->discussionFields([]))();

    expect(namingProblems(hasAssistant: false))->toBe(['NotedResource lets people ask an assistant that the panel lacks: add assistant() to the [noted] panel, or drop discussionFields().']);
});

it('gives the words of rich text, without the addresses in it', function () {
    noted(fn (Columns $dispatch): AiAccess => AiAccess::none()->discussionFields([$dispatch->headline, $dispatch->memo]))();
    $definition = Panel::make('noted')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([NotedResource::class])->definition();
    $dispatch = dispatched(publication('forge'), ['memo' => '<p>Ask <a href="https://desk.example.com/x">the desk</a> &amp; wait.</p><ul><li>One</li></ul><figure><img src="https://x.example.com/a.png"><figcaption>The desk</figcaption></figure><p>Bye.</p>']);

    $texts = app(PanelSession::class)->within($definition, 'en', fn (): array => app(DiscussionFields::class)->of(PanelResources::build($definition, app())[NotedResource::class], $dispatch));

    expect($texts)
        ->toBe([['Headline', 'Night train'], ['Memo', "Ask the desk & wait.\nOne\nThe desk\nBye."]]);
});

it('tells of a messages table without the columns of an answer', function () {
    Schema::table(Messages::TABLE, fn (Blueprint $table) => $table->dropColumn(Messages::ANSWER_COLUMNS));
    $panel = fn (): array => CollaborationProblems::migrated(
        $definition = Panel::make('noted')->renderer(PlainRenderer::class)->accessFor('open-admin')->databaseNotifications()->discussions()->assistant(Assistant::make())->resources([NotedResource::class])->definition(),
        PanelResources::build($definition, app()),
    );
    expect($panel())->toBe([]);

    noted(fn (): AiAccess => AiAccess::none()->discussionFields([]))();
    expect($panel())->toHaveCount(1)->and($panel()[0])->toContain("ulid('answers_id')", "string('answer_status', 16)", "json('answer_read')");
});
