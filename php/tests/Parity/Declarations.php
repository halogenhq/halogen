<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Carbon\WeekDay;
use Closure;
use Halogen\Action\Action;
use Halogen\Action\ActionGroup;
use Halogen\Action\AssociateAction;
use Halogen\Action\AttachAction;
use Halogen\Action\BuiltinAction;
use Halogen\Action\BulkAction;
use Halogen\Action\ClientAction;
use Halogen\Action\CreateAction;
use Halogen\Action\Definition;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\EditAction;
use Halogen\Action\ExportAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\ImportAction;
use Halogen\Action\Item;
use Halogen\Action\RestoreAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Action\UrlAction;
use Halogen\Action\ViewAction;
use Halogen\Ai\AiAccess as OpenedToAi;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Export\Exporter;
use Halogen\Form\Actions;
use Halogen\Form\AiAccess;
use Halogen\Form\Checkbox;
use Halogen\Form\CheckboxList;
use Halogen\Form\CodeEditor;
use Halogen\Form\ColorPicker;
use Halogen\Form\DateRangePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\IconPicker;
use Halogen\Form\KeyValue;
use Halogen\Form\Markdown;
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\OneTimeCodeInput;
use Halogen\Form\PhoneInput;
use Halogen\Form\Radio;
use Halogen\Form\SaveButton;
use Halogen\Form\Select;
use Halogen\Form\Slider;
use Halogen\Form\TagsInput;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Form\TreeSelect;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\RelationManager;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RegisteredManager;
use Halogen\Resource;
use Halogen\Schema\ActionSize;
use Halogen\Schema\Autocapitalize;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\CalendarView;
use Halogen\Schema\Color;
use Halogen\Schema\ColorFormat;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\CustomColor;
use Halogen\Schema\DateRange;
use Halogen\Schema\DateStyle;
use Halogen\Schema\Derive;
use Halogen\Schema\DropdownPlacement;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\FontFamily;
use Halogen\Schema\FontWeight;
use Halogen\Schema\GridDirection;
use Halogen\Schema\Icon;
use Halogen\Schema\IconPosition;
use Halogen\Schema\IconSize;
use Halogen\Schema\Interval;
use Halogen\Schema\Language;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Operation;
use Halogen\Schema\PanelLayout;
use Halogen\Schema\PhoneFormat;
use Halogen\Schema\RecordActionsPosition;
use Halogen\Schema\RecordClick;
use Halogen\Schema\SelectPosition;
use Halogen\Schema\SplitKey;
use Halogen\Schema\TableDensity;
use Halogen\Schema\TextSize;
use Halogen\Schema\Width;
use Halogen\Table\Average;
use Halogen\Table\Board;
use Halogen\Table\Calendar;
use Halogen\Table\CheckboxColumn;
use Halogen\Table\ColorColumn;
use Halogen\Table\Column;
use Halogen\Table\Column as TableColumn;
use Halogen\Table\ColumnGroup;
use Halogen\Table\Count;
use Halogen\Table\CustomSummary;
use Halogen\Table\DateConstraint;
use Halogen\Table\DateFilter;
use Halogen\Table\Filter;
use Halogen\Table\FiltersGrid;
use Halogen\Table\FiltersSection;
use Halogen\Table\FormFilter;
use Halogen\Table\Group;
use Halogen\Table\IconColumn;
use Halogen\Table\ImageColumn;
use Halogen\Table\Panel;
use Halogen\Table\ProgressColumn;
use Halogen\Table\QueryBuilder;
use Halogen\Table\QueryFilter;
use Halogen\Table\Range;
use Halogen\Table\SelectColumn;
use Halogen\Table\SelectConstraint;
use Halogen\Table\SelectFilter;
use Halogen\Table\SparklineColumn;
use Halogen\Table\Split;
use Halogen\Table\Stack;
use Halogen\Table\Sum;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;
use Halogen\Table\TextInputColumn;
use Halogen\Table\ToggleColumn;
use Halogen\Tests\Parity\Actions\Archive;
use Halogen\Tests\Parity\Actions\ArchiveSelected;
use Halogen\Tests\Parity\Actions\CheckLinks;
use Halogen\Tests\Parity\Actions\DraftSelected;
use Halogen\Tests\Parity\Actions\Duplicate;
use Halogen\Tests\Parity\Actions\Feature;
use Halogen\Tests\Parity\Actions\FeatureSelected;
use Halogen\Tests\Parity\Actions\HandOver;
use Halogen\Tests\Parity\Actions\Pin;
use Halogen\Tests\Parity\Actions\Publish;
use Halogen\Tests\Parity\Actions\PublishSelected;
use Halogen\Tests\Parity\Actions\ShortenTitle;
use Halogen\Tests\Parity\Actions\SuggestKeywords;
use Halogen\Tests\Parity\Actions\Unpublish;
use Halogen\Tests\Parity\Trash\PostResource;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use SortDirection;

use function Halogen\Form\field;

/** What PHP's builders say for each corpus file, one declaration for each of its cases and in their order. */
final class Declarations
{
    /** @return array<string, list<Form>> */
    public static function forms(): array
    {
        $post = new Columns(Post::class);
        $user = new Columns(User::class);
        $article = new Columns(Article::class);

        return [
            'ai-access' => [Form::make([AiAccess::make()])],
            'file-upload' => [
                Form::make([
                    FileUpload::make($post->cover)->image()->maxSize(2048),
                    FileUpload::make($post->gallery)->acceptedFileTypes('image/png', 'image/jpeg')->reorderable(),
                ]),
            ],
            'file-upload-handling' => [
                Form::make([
                    FileUpload::make($post->cover)->avatar()->circleCropper(),
                    FileUpload::make($post->gallery)->imageDimensions(minWidth: 1200)->imageAspectRatio('16:9')->minSize(10)->maxFiles(6)
                        ->imageEditorAspectRatios('16:9', '1:1')->automaticallyResizeToWidth(1920)->maxParallelUploads(2)
                        ->withoutPasting()->panelLayout(PanelLayout::Grid)->appendFiles(),
                ]),
                Form::make([
                    FileUpload::make($post->gallery)->downloadable()->openable()->withoutPreviews()->withoutDeleting(),
                ]),
            ],
            ...Layouts::forms(),
            ...Lists::forms(),
            ...Editors::forms(),
            'form-actions' => [
                Form::make([
                    TextInput::make($post->title)->hintAction(ShortenTitle::class),
                    TextInput::make($post->slug)
                        ->hintAction(ClientAction::set('Generate from title', $post->slug, $post->title, Derive::Slug))
                        ->suffixAction(ClientAction::copy('Copy slug', $post->slug)->icon(Icon::Copy)->iconButton()),
                    TextInput::make($post->keywords)->nullable()->prefixAction(SuggestKeywords::class),
                    Actions::make([CheckLinks::class]),
                ]),
            ],
            'select' => [
                Form::make([
                    Select::make($post->status)->options(['draft' => 'Draft', 'review' => 'In review', 'published' => 'Published'])->required()->default('draft'),
                ]),
                Form::make([
                    Select::make($post->tags)->multiple()->options(['rust' => 'Rust', 'ops' => 'Operations', 'web' => 'Web'])->searchable()->minItems(1)->maxItems(3),
                ]),
                Form::make([
                    Select::boolean($post->sponsored),
                ]),
                Form::make([
                    Select::make($post->category)->nullable()->optionGroups([
                        'Engineering' => ['rust' => 'Rust', 'web' => 'Web'],
                        'Community' => ['events' => 'Events', 'jobs' => 'Jobs'],
                    ])->disabledOptions('jobs'),
                ]),
                Form::make([
                    Select::relationship($post->author->name)->searchable()->preload(),
                ]),
                Form::make([
                    Select::belongsToMany($article->author->name)->label('Authors')->searchable(),
                ]),
                Form::make([
                    Select::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published']),
                    Select::make($post->category)->nullable()->optionsUsing(fn (string $status): array => [], $post->status),
                ]),
            ],
            'select-choices' => [
                Form::make([
                    Select::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published'])
                        ->descriptions(['draft' => 'Only the staff can read it.'])->icons(['published' => Icon::Globe])
                        ->searchable()->emptyMessage('No such status.')->position(SelectPosition::Top)->prefix('Now')->suffixIcon(Icon::Info),
                ]),
                Form::make([
                    Select::make($post->tags)->multiple()->options(['rust' => 'Rust', 'ops' => 'Operations'])->reorderable(),
                ]),
                Form::make([
                    Select::relationship($post->author->name)->searchDebounce(500),
                ]),
            ],
            'select-parents' => [
                Form::make([
                    Select::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published']),
                    TextInput::make($post->reading_time)->integer()->nullable(),
                    Select::make($post->category)->nullable()->optionsUsing(fn (string $status, string $time): array => [], $post->status, $post->reading_time),
                ]),
            ],
            'choice-parents' => [
                Form::make([
                    Select::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published']),
                    Radio::make($post->category)->nullable()->optionsUsing(fn (string $status): array => [], $post->status),
                    CheckboxList::make($post->tags)->optionsUsing(fn (string $status, string $category): array => [], $post->status, $post->category),
                    ToggleButtons::make($post->channels)->multiple()->optionsUsing(fn (string $status): array => [], $post->status),
                ]),
            ],
            'select-search-results' => [
                Form::make([
                    Select::make($post->category)->nullable()->searchResultsUsing(fn (string $search): array => [])->optionLabelsUsing(fn (array $values): array => []),
                ]),
            ],
            'tree-select' => [
                Form::make([
                    TreeSelect::relationship($post->author->name, $post->author->mentor_id)->label('Mentor')->expanded(),
                ]),
            ],
            'morph-to-select' => [
                Form::make([
                    MorphToSelect::make($post->lead, [
                        MorphType::make(Article::class, fn (Columns $article) => $article->title),
                        MorphType::make(Meetup::class, fn (Columns $meetup) => $meetup->title)->label('Event'),
                    ])->nullable(),
                ]),
                Form::make([
                    MorphToSelect::make($post->target, [MorphType::make(Article::class, fn (Columns $article) => $article->title)])
                        ->label('Opens')->placeholder('Search the archive')->required()
                        ->hint('Articles alone')
                        ->helperText(Markdown::make('Readers land on [the archive](https://theforge.test/archive) from the banner.')),
                ]),
            ],
            'text-input' => [
                Form::make([
                    TextInput::make($post->title)->required()->maxLength(120)->placeholder('A headline')
                        ->helperText('Shown in lists and feeds.')->hint('Keep it short')->hintIcon(Icon::Info)->autofocus(),
                ]),
                Form::make([
                    TextInput::make($user->email)->email()->unique(),
                    TextInput::make($user->phone)->tel()->nullable(),
                    TextInput::make($user->website)->url()->nullable(),
                ]),
                Form::make([
                    TextInput::make($user->password)->password()->revealable()->requiredOn(Operation::Create),
                ]),
                Form::make([
                    TextInput::make($post->fee)->nullable()->minValue(0)->maxValue(10_000)->step(0.5)->prefix('$')->suffix('USD'),
                    TextInput::make($post->reading_time)->nullable()->minValue(1)->suffix('min'),
                ]),
                Form::make([
                    TextInput::make($post->slug)->prefixIcon(Icon::Link)->suffixIcon(Icon::Globe),
                ]),
                Form::make([
                    TextInput::make($post->slug)->readOnly(),
                    TextInput::make($post->title)->disabledOn(Operation::Edit),
                    TextInput::make($post->excerpt)->nullable()->hiddenLabel(),
                    TextInput::make($post->keywords)->nullable()->hiddenOn(Operation::Edit),
                ]),
                Form::make([
                    Toggle::make($post->published),
                    TextInput::make($post->slug)->visibleWhen(field($post->published)->isTrue())->requiredWhen(field($post->status)->eq('published')),
                    TextInput::make($post->keywords)->nullable()->hiddenWhen(field($post->status)->isIn(['draft', 'archived'])),
                    TextInput::make($post->excerpt)->nullable()->disabledWhen(field($post->title)->blank()),
                ]),
                Form::make([
                    TextInput::make($post->title)->columnSpanFull(),
                    TextInput::make($post->slug)->columnSpan(2)->columnStart(['default' => 1, 'xl' => 2])->columnOrder(['default' => 0, 'xl' => -1]),
                ])->columns(['default' => 1, 'md' => 2, 'xl' => 3]),
                Form::make([
                    TextInput::make($post->title),
                ]),
                Form::make([
                    TextInput::make($post->title)->required()->helperText('Shown in lists and feeds.'),
                    TextInput::make($post->slug),
                ]),
            ],
            'textarea' => [
                Form::make([
                    Textarea::make($post->excerpt)->nullable()->rows(3)->maxLength(300),
                    Textarea::make($post->keywords)->nullable()->autosize()->default('rust, ops'),
                ]),
            ],
            'toggle' => [
                Form::make([
                    Toggle::make($post->published)->default(true)->onIcon(Icon::Eye)->offIcon(Icon::EyeOff)->onColor(Color::Success)->offColor(Color::Danger),
                    Toggle::make($post->sponsored)->withoutInline(),
                ]),
            ],
            'checkbox' => [
                Form::make([
                    Checkbox::make($post->published)->default(true),
                    Checkbox::make($post->sponsored)->label('I disclose the sponsor')->accepted(),
                    Checkbox::make($post->featured)->label('Leave it off the front page')->declined(),
                ]),
            ],
            'date-time-picker' => [
                Form::make([
                    DateTimePicker::make($post->published_at)->withoutSeconds()->timezone('Europe/Paris')->prefixIcon(Icon::Calendar),
                    DateTimePicker::make($post->embargo_on)->minDate(Date::create(2026))->maxDate(Date::create(2026, 12, 31))->suffixIcon(Icon::Clock),
                    DateTimePicker::make($post->created_at)->disabled(),
                ]),
            ],
            'hidden' => [
                Form::make([
                    Hidden::make($post->author_id)->default(3),
                    TextInput::make($post->title),
                ]),
            ],
            'field-state' => [
                Form::make([
                    TextInput::make($post->title),
                    TextInput::make($post->category)->nullable(),
                    TextInput::make($post->slug)->deriveFrom($post->title, Derive::Uppercase),
                    TextInput::make($post->excerpt)->nullable()->deriveFrom($post->title, Derive::Trim),
                    TextInput::make($post->keywords)->nullable()->deriveFromTemplate('{} | {}', $post->title, $post->category),
                ]),
                Form::make([
                    Toggle::make($post->published),
                    TextInput::make($post->slug)->visibleWhen(field($post->published)->isTrue())->dehydratedWhenHidden(),
                ]),
            ],
            'choice-defaults' => [
                Form::make([
                    Select::make($post->author_id)->label('Author')->options([1 => 'Ada', 2 => 'Grace'])->default(2),
                    Radio::make($post->reading_time)->nullable()->options([5 => 'Five minutes', 10 => 'Ten minutes'])->default(5),
                ]),
            ],
            'choice-details' => [
                Form::make([
                    CheckboxList::make($post->channels)->options(['web' => 'Website', 'newsletter' => 'Newsletter', 'print' => 'Print'])
                        ->columns(2)->gridDirection(GridDirection::Column)->searchable()->maxItems(2)
                        ->descriptions(['print' => 'The quarterly issue.'])->disabledOptions('print'),
                ]),
                Form::make([
                    Radio::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published', 'sent' => 'Sent'])
                        ->columns(3)->disabledOptionsUsing(fn (string $value): bool => $value === 'sent'),
                    ToggleButtons::make($post->channels)->multiple()->options(['web' => 'Website', 'newsletter' => 'Newsletter'])
                        ->icons(['web' => Icon::Globe, 'newsletter' => Icon::Mail])
                        ->tooltips(['web' => 'On the website', 'newsletter' => 'In the newsletter'])
                        ->hiddenButtonLabels()->size(ActionSize::Sm)->fullWidth(),
                ]),
                Form::make([
                    KeyValue::make($post->sources)->withoutAdding()->withoutDeleting()->withoutEditingKeys(),
                    TagsInput::make($post->tags)->tagPrefix('#')->splitKeys(SplitKey::Comma, SplitKey::Space)->color(Color::Info)->maxItems(3),
                ]),
            ],
            'radio' => [
                Form::make([
                    Radio::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published'])->default('draft')
                        ->descriptions(['draft' => 'Only staff see it.', 'published' => 'Everyone sees it.']),
                    Radio::boolean($post->sponsored)->inline(),
                ]),
                Form::make([
                    Radio::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published'])->default('draft')
                        ->descriptions(['draft' => 'Only staff see it.', 'published' => 'Everyone sees it.'])
                        ->cards()->icons(['draft' => Icon::Pencil, 'published' => Icon::Globe])->columns(2),
                ]),
            ],
            'checkbox-list' => [
                Form::make([
                    CheckboxList::make($post->channels)->options(['web' => 'Website', 'newsletter' => 'Newsletter', 'social' => 'Social media'])
                        ->columns(2)->bulkToggleable(),
                ]),
                Form::make([
                    CheckboxList::make($post->channels)->options(['web' => 'Website'])->optionGroups([
                        'Email' => ['newsletter' => 'Newsletter', 'digest' => 'Weekly digest'],
                        'Paper' => ['print' => 'Print'],
                    ])->disabledOptions('print'),
                ]),
                Form::make([
                    CheckboxList::make($post->channels)->options(['web' => 'Website', 'newsletter' => 'Newsletter'])
                        ->descriptions(['newsletter' => 'Every Friday.'])->cards()->icons(['newsletter' => Icon::Mail]),
                ]),
            ],
            'toggle-buttons' => [
                Form::make([
                    ToggleButtons::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published'])->default('draft')
                        ->colors(['draft' => Color::Gray, 'published' => Color::Success])
                        ->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])->grouped(),
                ]),
                Form::make([
                    ToggleButtons::make($post->channels)->multiple()->options(['web' => 'Website', 'newsletter' => 'Newsletter']),
                    ToggleButtons::boolean($post->sponsored),
                ]),
            ],
            'tags-input' => [
                Form::make([
                    TagsInput::make($post->tags)->suggestions('rust', 'ops', 'web'),
                    TagsInput::separated($post->keywords, ','),
                ]),
                Form::make([
                    TagsInput::make($post->tags)->suggestions('rust', 'ops', 'web')->withoutNewTags()->emptyMessage('No topic matches.'),
                ]),
            ],
            'key-value' => [
                Form::make([
                    KeyValue::make($post->sources)->keyLabel('Outlet')->valueLabel('Link')->keyPlaceholder('The Forge')->valuePlaceholder('https://'),
                ]),
                Form::make([
                    KeyValue::make($post->links)->keyLabel('Outlet')->valueLabel('Link')->reorderable(),
                ]),
            ],
            'color-picker' => [
                Form::make([
                    ColorPicker::make($post->accent_color)->nullable()->default('#f97316'),
                ]),
            ],
            'icon-picker' => [
                Form::make([
                    IconPicker::make($post->icon)->nullable()->default(Icon::Newspaper),
                ]),
                Form::make([
                    IconPicker::make($post->icon)->nullable(),
                ]),
                Form::make([
                    IconPicker::make($post->icon)->nullable(),
                ]),
            ],
            'slider' => [
                Form::make([
                    Slider::make($post->reading_time)->nullable()->minValue(1)->maxValue(60)->step(1),
                    Slider::range($post->fee_range)->nullable()->maxValue(500)->step(25),
                ]),
            ],
            'code-editor' => [
                Form::make([
                    CodeEditor::make($post->schema_markup)->nullable()->language(Language::Json),
                    CodeEditor::make($post->keywords)->nullable(),
                ]),
            ],
            'money-input' => [
                Form::make([
                    TextInput::make($post->fee)->nullable()->money('USD'),
                ]),
                Form::make([
                    TextInput::make($post->reading_time)->nullable()->label('Deposit')->money('KWD')->minorUnits(),
                ]),
            ],
            'text-details' => [
                Form::make([
                    TextInput::make($post->fee)->nullable()->moneyMask()->prefix('$'),
                    TextInput::make($post->slug)->mask('99-aaaa'),
                    TextInput::make($post->category)->nullable()->datalist('Rust', 'Laravel')->autocapitalize(Autocapitalize::Words),
                    TextInput::make($post->title)->copyable()->mergeTags(['first_name' => 'First name']),
                ]),
                Form::make([
                    Toggle::make($post->sponsored)->accepted(),
                    Textarea::make($post->excerpt)->nullable()->cols(40)->withoutGrammarly(),
                ]),
                Form::make([
                    ColorPicker::make($post->accent_color)->nullable()->swatches('#ef4444', '#f59e0b'),
                    ColorPicker::make($post->content)->nullable()->format(ColorFormat::Oklch)->alpha(),
                ]),
            ],
            'one-time-code-input' => [
                Form::make([
                    OneTimeCodeInput::make($post->slug)->required()->submitOnCompletion(),
                    OneTimeCodeInput::make($post->keywords)->nullable()->length(4),
                ]),
            ],
            'time-picker' => [
                Form::make([
                    TimePicker::make($post->newsletter_at)->withoutSeconds(),
                ]),
            ],
            'time-picker-steps' => [
                Form::make([
                    TimePicker::make($post->newsletter_at)->minTime('07:00')->maxTime('10:00')->minutesStep(30),
                ]),
            ],
            'date-time-picker-calendar' => [
                Form::make([
                    DateTimePicker::make($post->published_at)->timezone('Europe/Paris')->minutesStep(15)->prefixIcon(Icon::Calendar),
                    DateTimePicker::make($post->embargo_on)->firstDayOfWeek(WeekDay::Monday)->disabledDates(Date::create(2026, 12, 25)),
                    DateTimePicker::make($post->created_at)->native()->disabled(),
                ]),
                Form::make([
                    DateTimePicker::make($post->launch_party_at)->withoutTimezone(),
                ]),
            ],
            'date-time-picker-wall-time' => [
                Form::make([
                    DateTimePicker::make($post->launch_party_at)->withoutTimezone()->withoutSeconds()
                        ->minDate(Date::create(2026))->maxDate(Date::create(2026, 12, 31)),
                ]),
            ],
            'live-fields' => [
                Form::make([
                    Select::make($post->category)->nullable()->options(['news' => 'News', 'guides' => 'Guides'])->afterStateUpdated(fn () => null),
                    TextInput::make($post->title)->afterStateUpdated(fn () => null)->liveOnBlur(),
                    TextInput::make($post->keywords)->nullable()->afterStateUpdated(fn () => null)->liveDebounced(500),
                    TextInput::make($post->slug),
                ]),
            ],
            'save-buttons' => [
                Form::make([
                    Select::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published']),
                    TextInput::make($post->keywords)->nullable(),
                ])->saveButtons([
                    SaveButton::make('send-to-press')->set($post->status, 'published')->visibleWhen(field($post->status)->eq('draft')),
                    SaveButton::make('retire')->label('Retire the article')->set($post->status, 'draft')->set($post->keywords, null)
                        ->hiddenOn(Operation::Create)->hiddenWhen(field($post->status)->eq('draft')),
                ]),
            ],
            'date-range-picker' => [
                Form::make([
                    DateRangePicker::make($post->starts_at, $post->ends_at)->label('When')->helperText('Venues book their rooms by the quarter hour.')
                        ->required()->timezone('Asia/Ho_Chi_Minh')->minutesStep(15),
                ]),
                Form::make([
                    DateRangePicker::make($post->starts_at, $post->ends_at)->label('When')->hiddenLabel()->required()->timezone('Asia/Ho_Chi_Minh')->minutesStep(15),
                ]),
                Form::make([
                    TextInput::make($post->title),
                    DateRangePicker::make($post->starts_at, $post->ends_at)->required()->withoutSeconds()->timezone('Asia/Ho_Chi_Minh')
                        ->visibleOn(Operation::Edit)->disabledWhen(field($post->title)->filled()),
                ]),
            ],
        ];
    }

    /**
     * The forms of a file whose other cases are lists or infolists, by the case's place.
     *
     * @return array<string, array<int, Form>>
     */
    public static function partialForms(): array
    {
        $post = new Columns(Post::class);

        return [
            'codes' => [
                0 => Form::make([
                    Select::country($post->category)->nullable()->label('Country')->only('SG', 'TH', 'VN')->preferred('VN'),
                    Select::timeZone($post->slug)->label('Time zone')->only('Asia/Ho_Chi_Minh', 'UTC'),
                    Select::currency($post->status)->label('Currency')->only('VND', 'USD'),
                    Select::language($post->tags)->multiple()->label('Languages')->only('en', 'vi'),
                ]),
            ],
            'phone-input' => [
                0 => Form::make([
                    PhoneInput::make($post->keywords)->nullable()->label('Phone')->helperText('The box office.')->defaultCountry('VN')->only('VN', 'SG', 'TH'),
                    PhoneInput::make($post->slug)->label('Desk')->required()->format(PhoneFormat::National)->autocomplete(Autocomplete::Off)->default('+842438260199'),
                ]),
                1 => Form::make([
                    PhoneInput::make($post->keywords)->nullable()->label('Phone')->defaultCountry('VN')->format(PhoneFormat::National),
                ]),
                2 => Form::make([
                    PhoneInput::make($post->keywords)->nullable()->label('Phone')->defaultCountry('VN'),
                ]),
            ],
        ];
    }

    /** @return list<\Halogen\Resource<Post>> */
    public static function tables(): array
    {
        return [
            self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title)->sortable(), TextColumn::make($post->status)])
                ->recordActions([])->toolbarActions([])->searchable([$post->title])->defaultSort($post->title, SortDirection::Descending)->poll(30)
                ->tabs([Tab::make('all')->label('All'), Tab::make('drafts')->label('Drafts')->icon(Icon::Pencil)->filter($post->status, 'draft')->badgeCount()])),
            self::titled(fn (Table $table): Table => $table->emptyStateHeading('No posts yet')->emptyStateDescription('Write the first one.')->emptyStateIcon(Icon::FileText)),
            new /** @extends \Halogen\Resource<Post> */ class extends Resource
            {
                protected string $model = Post::class;

                public function hasStickyFormActions(): bool
                {
                    return false;
                }

                public function form(Columns $post): Form
                {
                    return Form::make([TextInput::make($post->title), TextInput::make($post->excerpt)]);
                }

                public function table(Columns $post): Table
                {
                    return Table::make([TextColumn::make($post->title)])->recordActions([])->toolbarActions([ImportAction::make(), ExportAction::make()]);
                }

                public function import(Columns $post): Importer
                {
                    return Importer::make([ImportColumn::make($post->title)->requiredMapping(), ImportColumn::make($post->excerpt)->label('Summary')])->csvEncoding('windows-1258')->maxRows(1000);
                }

                public function export(Columns $post): Exporter
                {
                    return Exporter::make();
                }
            },
        ];
    }

    /**
     * The tables of relation managers, whose relations need the application.
     *
     * @return array<string, Closure(): list<ManagedResource>>
     */
    public static function managers(): array
    {
        return [
            'relation-manager-actions' => fn (): array => [
                self::managed((new Columns(User::class))->reviews, [CreateAction::make(), AttachAction::make()], [EditAction::make(), DetachAction::make()]),
                self::managed((new Columns(User::class))->posts, [AssociateAction::make()], [DeleteAction::make(), DissociateAction::make()]),
            ],
        ];
    }

    /** @return array<string, array<int, resource<Post>|PostResource>> */
    public static function resources(): array
    {
        return [
            'record-actions' => [
                self::rows(ViewAction::make(), EditAction::make(), DeleteAction::make()),
                self::rows(DeleteAction::make()),
                self::rows(ViewAction::make()->inModal()),
                self::rows(Feature::class, Pin::class, Archive::class, UrlAction::make('View on the blog')->url('/blog/1')->openUrlInNewTab()),
                self::rows(Publish::class),
                self::rows(HandOver::class),
                self::rows(ActionGroup::make([Unpublish::class, Duplicate::class, UrlAction::make('Preview')->url('/preview/1')])),
            ],
            'toolbar-actions' => [
                self::toolbar(PublishSelected::class, DeleteBulkAction::make()),
                self::toolbar(ActionGroup::make([ArchiveSelected::class, FeatureSelected::class])),
            ],
            'soft-deletes' => [
                new PostResource(fn (Table $table): Table => $table->recordActions([DeleteAction::make(), RestoreAction::make(), ForceDeleteAction::make()])),
                new PostResource(fn (Table $table): Table => $table->toolbarActions([DeleteBulkAction::make(), RestoreBulkAction::make(), ForceDeleteBulkAction::make()])),
            ],
            'optimistic-actions' => [
                self::toolbar(DraftSelected::class),
            ],
            'action-presentation' => [
                self::rows(
                    Feature::using(fn (Definition $action): Definition => $action->badge()->color(Color::Info)),
                    Pin::using(fn (Definition $action): Definition => $action->outlined()->size(ActionSize::Lg)->iconPosition(IconPosition::After)),
                    Archive::using(fn (Definition $action): Definition => $action->button()->labeledFrom(ContainerSize::Lg)),
                    Duplicate::using(fn (Definition $action): Definition => $action->countBadge(new NavigationBadge(color: Color::Warning, label: '3'))),
                ),
                self::rows(ActionGroup::make([
                    Duplicate::class,
                    ActionGroup::make([Unpublish::class])->label('Danger zone'),
                ])->dropdownPlacement(DropdownPlacement::TopStart)->maxHeight(240)),
                self::rows(ActionGroup::make([Pin::class, Archive::class])->buttonGroup()),
            ],
            'text-column' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title)->sortable()->searchable()->description($post->excerpt)->lineClamp(2),
                    TextColumn::make($post->status)->badge()->colors(['draft' => Color::Gray, 'published' => Color::Success])->labels(['published' => 'Live']),
                    TextColumn::make($post->published_at)->dateTime()->sortable()->placeholder('Not yet'),
                    TextColumn::make($post->created_at)->since(),
                    TextColumn::make($post->embargo_on)->date(),
                    TextColumn::make($post->fee)->money('USD'),
                    TextColumn::make($post->reading_time)->numeric(0)->suffix(' min'),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->tags)->list()->limitList(1),
                    TextColumn::make($post->slug)->limit(20)->copyable()->color(Color::Primary)->icon(Icon::Link)->tooltip("The post's URL"),
                    TextColumn::make($post->status)->prefix('Status: ')->default('draft'),
                    TextColumn::computed('words', fn (Post $post): int => str_word_count($post->title))->numeric(0),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::relationship($post->author->name)->avatar()->sortable()->searchable(),
                    TextColumn::count($post->author)->label('Authors'),
                    TextColumn::sum($post->author->id)->label('Author ids'),
                    TextColumn::max($post->comments->created_at)->label('Last comment')->date(),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title)->toggleable()->width('40%'),
                    TextColumn::make($post->slug)->toggleableHiddenByDefault(),
                    TextColumn::make($post->status)->visibleFrom(ContainerSize::ThreeXl)->headerTooltip('Where the post is in its review'),
                ]),
            ],
            'column-details' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->id)->label('ID'),
                    TextColumn::make($post->title),
                    TextColumn::make($post->featured),
                    IconColumn::exists($post->author)->label('Credited'),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    TextColumn::make($post->status)->headerTooltip('Where the post is in its review'),
                ]),
            ],
            'custom-colors' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title)->color(new CustomColor('teal')),
                    TextColumn::make($post->status)->badge()->colors(['draft' => Color::Gray, 'published' => new CustomColor('teal')]),
                    IconColumn::boolean($post->featured)->trueIcon(Icon::Star)->trueColor(new CustomColor('teal')),
                ]),
            ],
            'column-presentation' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title)->size(TextSize::Lg)->weight(FontWeight::Bold)->cardTitle(),
                    TextColumn::make($post->slug)->fontFamily(FontFamily::Mono)->cardMeta(),
                    TextColumn::make($post->content)->markdown()->lineClamp(2)->cardMeta(),
                    TextColumn::make($post->excerpt)->words(3),
                    TextColumn::make($post->created_at)->since()->dateTooltip(),
                    TextColumn::make($post->published_at)->dateTime()->dateStyle(DateStyle::Long)->timezone('America/New_York'),
                    TextColumn::make($post->tags)->bulleted()->limitList(1)->expandableLimitedList(),
                    TextColumn::make($post->keywords)->separator()->badge()->cardBadge(),
                    TextColumn::make($post->fee_cents)->label('Fee')->money('USD')->divideBy(100),
                    TextColumn::make($post->views)->numeric()->compact()->locale('en-US'),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title)->descriptionUsing(fn (Post $post): ?string => $post->excerpt),
                    TextColumn::make($post->status)->badge()->colorUsing(fn (): Color => Color::Warning)->iconUsing(fn (): Icon => Icon::Clock),
                    IconColumn::boolean($post->featured)->tooltipUsing(fn (): string => 'On the front page'),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    IconColumn::make($post->channels)->icons(['email' => Icon::Mail, 'web' => Icon::Globe])->size(IconSize::Lg)->wrap(),
                    ImageColumn::make($post->gallery)->decorative()->stacked()->limit(2)->imageWidth(32)->square()->ring(3)->overlap(12)->wrap(),
                    ColorColumn::make($post->accent_color)->copyable(),
                ]),
            ],
            'table-options' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    ColumnGroup::make('Publishing', [IconColumn::boolean($post->published), TextColumn::make($post->status)->action(Archive::class)])->wrapHeader(),
                ])->recordActions([Archive::class])->toolbarActions([])->heading('Moderation queue')->description('What waits for an editor.')
                    ->striped()->columnBorders()->recordColorUsing(fn (Post $post): ?Color => $post->featured ? Color::Warning : null)),
                self::titled(fn (Table $table, Columns $post): Table => $table
                    ->expand(Infolist::make([TextEntry::make($post->excerpt)]))->recordClick(RecordClick::Expand)->expandSingle()),
            ],
            'table-layout' => [
                self::toggled(fn (Table $table): Table => $table->selectable()->density(TableDensity::Comfortable)->withoutQueryPersistence()),
                self::toggled(fn (Table $table): Table => $table),
                self::rows(),
            ],
            'table-cards' => [self::cards(), self::cards()],
            'table-pagination' => [
                self::titled(fn (Table $table): Table => $table->extremePaginationLinks()),
                self::titled(fn (Table $table): Table => $table->paginated([10, 25])->allPaginationPageOption()),
                self::toolbar(PublishSelected::class),
            ],
            'table-counts' => [
                self::titled(fn (Table $table): Table => $table->countLimit(100)),
                self::columns(fn (Columns $post): array => [TextColumn::make($post->title)->searchable()]),
            ],
            'lazy-column-state' => [
                self::columns(fn (Columns $post): array => [TextColumn::make($post->title)->cardTitle(), TextColumn::computed('reach', fn (Post $post): string => 'Trending')->lazy()->cardMeta()]),
            ],
            'table-query' => [
                self::grouped(fn (Group $group): Group => $group->collapsible()),
                self::grouped(fn (Group $group): Group => $group->collapsible()),
                self::grouped(fn (Group $group): Group => $group->collapsed()),
                self::titled(fn (Table $table): Table => $table->tabs([Tab::make('all'), Tab::make('drafts')->badgeCount()->badgeColor(Color::Warning)])->defaultTab('drafts')),
                self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title)->searchable(), TextColumn::make($post->status)->searchableIndividually()])
                    ->recordActions([])->toolbarActions([])->searchDebounce(250)),
            ],
            'editable-columns' => [self::list(fn (Columns $post): Table => Table::make([
                TextColumn::make($post->title)->cardTitle(),
                ToggleColumn::make($post->featured)->onIcon(Icon::Star)->onColor(Color::Success)->cardMeta(),
                CheckboxColumn::make($post->published)->withoutOptimistic()->cardMeta(),
                SelectColumn::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published', 'archived' => 'Archived'])->disabledOptions('archived')->placeholder('No status'),
                SelectColumn::make($post->author_id)->label('Author')->options(['3' => 'Ada', '4' => 'Linus'])->searchableOptions(),
                TextInputColumn::make($post->reading_time)->nullable()->placeholder('0')->suffix('min'),
                TextInputColumn::make($post->fee)->nullable()->step(0.01)->prefix('$')->suffixIcon(Icon::Tag)->suffixIconColor(Color::Gray),
            ])->recordActions([])->toolbarActions([]))],
            'select-column-relationship' => [self::list(fn (Columns $post): Table => Table::make([
                TextColumn::make($post->title),
                SelectColumn::relationship($post->author->name)->label('Author')->colorUsing(fn (): ?Color => null),
            ])->recordActions([])->toolbarActions([]))],
            'board' => [
                self::titled(fn (Table $table, Columns $post): Table => $table->board(Board::make($post->stage)->columns(['draft' => 'Draft', 'ready' => 'Ready'])
                    ->colors(['draft' => Color::Gray, 'ready' => Color::Success])->icons(['draft' => Icon::PencilLine, 'ready' => Icon::CircleCheck]))),
                self::titled(fn (Table $table, Columns $post): Table => $table->board(Board::relationship($post->author->name))),
            ],
            'calendar' => [
                self::titled(fn (Table $table, Columns $post): Table => $table->calendar(Calendar::make($post->published_at)->title($post->title))),
                self::titled(fn (Table $table, Columns $post): Table => $table->calendar(Calendar::make($post->embargo_on)->defaultView(CalendarView::Agenda)->withoutMoves())),
                self::titled(fn (Table $table, Columns $post): Table => $table->calendar(Calendar::make($post->published_at)->title($post->title)->color(Color::Success))),
            ],
            'reordering' => array_fill(0, 2, self::titled(fn (Table $table, Columns $post): Table => $table->reorderable($post->position))),
            'tree' => [
                self::titled(fn (Table $table, Columns $post): Table => $table->defaultSort($post->position)->tree($post->parent)),
                self::titled(fn (Table $table, Columns $post): Table => $table->defaultSort($post->position)->tree($post->parent)),
                self::titled(fn (Table $table, Columns $post): Table => $table->reorderable($post->position)->tree($post->parent)->maxDepth(2)),
            ],
            'summaries' => [
                self::footed(fn (Columns $post): array => [
                    TextColumn::make($post->title)->cardTitle(),
                    TextColumn::make($post->fee)->money('USD')->summarize(Sum::make()->label('Total fees'), Average::make())->cardMeta(),
                    TextColumn::make($post->reading_time)->numeric(0)->suffix(' min')->summarize(Range::make())->cardMeta(),
                ]),
                self::footed(fn (Columns $post): array => [TextColumn::make($post->title)->cardTitle(), TextColumn::make($post->fee)->money('USD')->summarize(Sum::make())->cardMeta()], true),
                self::footed(fn (Columns $post): array => [
                    TextColumn::make($post->title)->summarize(CustomSummary::make('first_title', DB::raw('min(title)'))->plain())->cardTitle(),
                    TextColumn::make($post->fee)->money('USD')->summarize(CustomSummary::make('unpaid', DB::raw('sum(case when published then 0 else fee end)')))->cardMeta(),
                ]),
                self::footed(fn (Columns $post): array => [
                    TextColumn::make($post->title)->cardTitle(),
                    TextInputColumn::make($post->reading_time)->nullable()->suffix('min')->summarize(Sum::make(), Range::make())->cardMeta(),
                    ProgressColumn::make($post->fee)->maxValue(2000)->summarize(Sum::make()->label('Total fees'))->cardMeta(),
                ]),
            ],
            'icon-counts' => [
                self::footed(fn (Columns $post): array => [
                    TextColumn::make($post->title)->cardTitle(),
                    IconColumn::boolean($post->published)->labels([true => 'Live', false => 'Not live'])->summarize(Count::make()->icons())->cardMeta(),
                ]),
                self::footed(fn (Columns $post): array => [
                    TextColumn::make($post->title)->cardTitle(),
                    IconColumn::make($post->status)->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])->labels(['draft' => 'Draft', 'published' => 'Published'])
                        ->iconOnly()->summarize(Count::make()->icons()->label('Posts'))->cardMeta(),
                ], true),
            ],
            'codes' => [self::columns(fn (Columns $post): array => [
                TextColumn::make($post->title),
                TextColumn::make($post->category)->label('Country')->countryName(),
                TextColumn::make($post->slug)->label('Time zone')->timeZoneName(),
                TextColumn::make($post->status)->label('Currency')->currencyName(),
                TextColumn::make($post->tags)->label('Languages')->languageName(),
            ])],
            'phone-input' => [self::columns(fn (Columns $post): array => [
                TextColumn::make($post->title),
                TextColumn::make($post->category)->label('Phone')->phone(),
                TextColumn::make($post->slug)->label('Desk')->phone(PhoneFormat::National),
            ])],
            'progress-column' => [self::columns(fn (Columns $post): array => [
                TextColumn::make($post->title),
                ProgressColumn::make($post->position)->label('Checklist')->max($post->reading_time)->sortable(),
                ProgressColumn::make($post->reading_time)->maxValue(20)->color(Color::Info)->placeholder('Not measured'),
                ProgressColumn::make($post->fee)->maxValue(2000)->lowerIsBetter(),
            ])],
            'record-currency' => [self::columns(fn (Columns $post): array => [
                TextColumn::make($post->title),
                TextColumn::make($post->fee)->moneyUsing(fn (): string => 'JPY'),
                TextColumn::make($post->reading_time)->label('Deposit')->money('EUR')->moneyUsing(fn (): null => null),
            ])],
            'minor-units' => [self::columns(fn (Columns $post): array => [
                TextColumn::make($post->title),
                TextColumn::make($post->fee)->moneyUsing(fn (): string => 'JPY')->minorUnits(),
                TextColumn::make($post->reading_time)->label('Deposit')->money('EUR')->minorUnits(),
            ])],
            'sparkline-column' => [self::columns(fn (Columns $post): array => [
                TextColumn::make($post->title),
                SparklineColumn::trend($post->comments->created_at)->per(Interval::Week)->label('Comments per week')->color(Color::Info)->placeholder('No comments'),
                SparklineColumn::loaded('views', fn (): array => []),
            ])],
            'record-peek' => [self::columns(fn (Columns $post): array => [
                TextColumn::make($post->title),
                TextColumn::relationship($post->author->name)->label('Author')->peek(),
            ])],
            'saved-views' => [self::footed(fn (Columns $post): array => [TextColumn::make($post->title), TextColumn::make($post->status)->sortable()])],
            'date-ranges' => [
                self::titled(fn (Table $table, Columns $post): Table => $table->filters([
                    DateFilter::make($post->published_at)->default(DateRange::Last7Days),
                    QueryBuilder::make()->label('Segment')->constraints([DateConstraint::make($post->published_at)->nullable()]),
                ])->filtersLayout(FiltersLayout::AboveContent)),
            ],
            'filter-forms' => [
                self::titled(fn (Table $table, Columns $post): Table => $table->filters([
                    SelectFilter::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published'])->alwaysVisible(),
                    TernaryFilter::make($post->featured),
                    QueryBuilder::make()->label('Segment')->alwaysVisible()->constraints([
                        TextConstraint::make($post->title),
                        SelectConstraint::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published']),
                    ]),
                ])->filtersLayout(FiltersLayout::BeforeContentCollapsible)->deferFilters()
                    ->filtersFormSchema([FiltersSection::make('Rules', ['builder'])->description('Posts that match every rule.')->collapsible()])),
                self::titled(fn (Table $table, Columns $post): Table => $table->filters([
                    TernaryFilter::make($post->featured),
                    FormFilter::make('reading_time', ReadingTime::class, fn (Columns $input): array => [
                        TextInput::make($input->min)->label('From')->integer()->nullable(),
                        TextInput::make($input->max)->label('To')->integer()->nullable(),
                    ])->queryUsing(fn (): null => null),
                ])->filtersLayout(FiltersLayout::BelowContent)->filtersFormSchema([FiltersGrid::make(['reading_time'])])),
                self::titled(fn (Table $table, Columns $post): Table => $table->filters([
                    SelectFilter::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published'])->alwaysVisible(),
                    TernaryFilter::make($post->featured)->promoted(),
                ])->filtersLayout(FiltersLayout::Modal)->filtersFormWidth(Width::Xl)->filtersFormMaxHeight('24rem')),
            ],
            'table-lazy-loaded' => [
                self::titled(fn (Table $table): Table => $table->lazyLoaded()),
            ],
            'cell-links' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    TextColumn::make($post->status)->urlUsing(fn (Post $post): string => "https://status.example.com/{$post->status}")->openUrlInNewTab(),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    ImageColumn::make($post->cover)->alt('The post\'s cover')->urlUsing(fn (Post $post): string => "https://example.com/covers/{$post->id}")->openUrlInNewTab(),
                ]),
            ],
            'table-chrome' => [
                self::chrome(RecordActionsPosition::BeforeCells),
                self::chrome(RecordActionsPosition::BeforeColumns),
            ],
            'filters' => [
                self::filters(fn (Columns $post): array => [
                    TernaryFilter::nullable($post->published_at)->name('published')->label('Published')->placeholder('Any')->trueLabel('Published')->falseLabel('Drafts'),
                    self::stages($post)->default('draft'),
                    DateFilter::make($post->published_at),
                    QueryFilter::make('long_reads')->toggle()->queryUsing(fn (Builder $query) => $query->where('reading_time', '>', 10)),
                ], fn (Table $table): Table => $table->filtersLayout(FiltersLayout::AboveContent)),
                self::filters(fn (Columns $post): array => [
                    SelectFilter::relationship($post->author->name)->searchable()->preload()->emptyOption()->emptyOptionLabel('Nobody'),
                    TernaryFilter::make($post->featured)->default(true),
                ]),
                self::filters(fn (Columns $post): array => [
                    SelectFilter::query('topics')->multiple()->placeholder('Any topic')
                        ->searchResultsUsing(fn (string $search): array => [$search => $search])
                        ->optionLabelsUsing(fn (array $topics): array => array_combine($topics, $topics))
                        ->queryUsing(fn (Builder $query, array $topics) => $query->whereIn('category', $topics)),
                ]),
            ],
            'filter-layouts' => [
                self::filters(
                    fn (Columns $post): array => [self::stages($post), DateFilter::make($post->published_at)->time()],
                    fn (Table $table): Table => $table->filtersLayout(FiltersLayout::AboveContent)->filtersFormColumns(['default' => 1, 'md' => 2, '2xl' => 3]),
                ),
                self::filters(
                    fn (Columns $post): array => [self::stages($post), DateFilter::make($post->published_at)->time()],
                    fn (Table $table): Table => $table->filtersFormColumns(['default' => 1, 'md' => 2])->filtersFormWidth(Width::Lg),
                ),
            ],
            'icon-column' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    IconColumn::boolean($post->published)->sortable(),
                    IconColumn::boolean($post->featured)->trueIcon(Icon::Star)->falseColor(Color::Gray),
                    IconColumn::make($post->status)->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])->colors(['published' => Color::Success]),
                ])->recordActions([])->toolbarActions([])),
            ],
            'text-column-icons' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    TextColumn::make($post->status)
                        ->badge()
                        ->labels(['draft' => 'Draft', 'published' => 'Published'])
                        ->colors(['draft' => Color::Gray, 'published' => Color::Success])
                        ->icons(['draft' => Icon::Pencil, 'published' => Icon::Check]),
                    TextColumn::make($post->tags)->badge()->icons(['rust' => Icon::Code]),
                    TextColumn::make($post->reading_time)->icon(Icon::Clock)->icons([7 => Icon::Zap]),
                ])->recordActions([])->toolbarActions([])),
            ],
            'icon-column-labels' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    IconColumn::boolean($post->published)->labels([true => 'Live', false => 'Not live']),
                    IconColumn::make($post->status)
                        ->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])
                        ->labels(['draft' => 'Draft', 'published' => 'Published'])
                        ->iconOnly(),
                ])->recordActions([])->toolbarActions([])),
            ],
            'image-column' => [
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    ImageColumn::make($post->cover)->alt('Cover')->circular()->imageHeight(40),
                    ImageColumn::make($post->gallery)->decorative()->stacked()->limit(2),
                ]),
                self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    ImageColumn::loaded('photos', fn (): array => [])->square()->limit(2),
                ]),
            ],
            'openable-images' => [
                1 => self::columns(fn (Columns $post): array => [
                    TextColumn::make($post->title),
                    ImageColumn::make($post->cover)->alt("The post's cover")->openable(),
                ]),
            ],
        ];
    }

    /** @return \Halogen\Resource<HttpLogEntry> */
    public static function named(): Resource
    {
        return new /** @extends \Halogen\Resource<HttpLogEntry> */ class extends Resource
        {
            protected string $model = HttpLogEntry::class;

            public function hasStickyFormActions(): bool
            {
                return false;
            }

            public function form(Columns $entry): Form
            {
                return Form::make([]);
            }

            public function table(Columns $entry): Table
            {
                return Table::make([TextColumn::make($entry->path)])->recordActions([])->toolbarActions([]);
            }
        };
    }

    /** @return \Halogen\Resource<HttpLogEntry> */
    public static function apart(): Resource
    {
        return new /** @extends \Halogen\Resource<HttpLogEntry> */ class extends Resource
        {
            protected string $model = HttpLogEntry::class;

            public function hasStickyFormActions(): bool
            {
                return false;
            }

            public function form(Columns $entry): Form
            {
                return Form::make([]);
            }

            public function table(Columns $entry): Table
            {
                return Table::make([TextColumn::make($entry->path)])->recordActions([])->toolbarActions([]);
            }

            public function hasRecordNavigation(): bool
            {
                return false;
            }
        };
    }

    /** @return \Halogen\Resource<HttpLogEntry> */
    public static function open(): Resource
    {
        return new /** @extends \Halogen\Resource<HttpLogEntry> */ class extends Resource
        {
            protected string $model = HttpLogEntry::class;

            public function hasStickyFormActions(): bool
            {
                return false;
            }

            public function form(Columns $entry): Form
            {
                return Form::make([]);
            }

            public function table(Columns $entry): Table
            {
                return Table::make([TextColumn::make($entry->path)])->recordActions([])->toolbarActions([]);
            }

            public function ai(Columns $columns): OpenedToAi
            {
                return OpenedToAi::read();
            }
        };
    }

    /**
     * A resource of posts, whose form holds the action.
     *
     * @return \Halogen\Resource<Post>
     */
    public static function posts(): Resource
    {
        return self::rows();
    }

    /**
     * @param  Item|class-string<Action<*, *>>  ...$actions
     * @return resource<Post>
     */
    private static function rows(Item|string ...$actions): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title)])->recordActions(array_values($actions))->toolbarActions([]));
    }

    /**
     * @param  Item|class-string<BulkAction<*, *>>  ...$actions
     * @return resource<Post>
     */
    private static function toolbar(Item|string ...$actions): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title)])->recordActions([])->toolbarActions(array_values($actions)));
    }

    /**
     * @param  Closure(Columns<Post>): list<TableColumn>  $columns
     * @return resource<Post>
     */
    private static function columns(Closure $columns): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make($columns($post))->recordActions([])->toolbarActions([]));
    }

    /**
     * @param  Closure(Columns<Post>): list<Filter>  $filters
     * @param  (Closure(Table): Table)|null  $laidOut
     * @return resource<Post>
     */
    private static function filters(Closure $filters, ?Closure $laidOut = null): Resource
    {
        $laidOut ??= fn (Table $table): Table => $table;

        return self::list(fn (Columns $post): Table => $laidOut(Table::make([TextColumn::make($post->title)])->filters($filters($post))->recordActions([])->toolbarActions([])));
    }

    /**
     * @param  Relation<*>  $relation
     * @param  list<CreateAction|AttachAction|AssociateAction>  $header
     * @param  list<BuiltinAction>  $rows
     */
    private static function managed(Relation $relation, array $header, array $rows): ManagedResource
    {
        $manager = new /** @extends RelationManager<Model, Model> */ class($relation, $header, $rows) extends RelationManager
        {
            /**
             * @param  Relation<*>  $relation
             * @param  list<CreateAction|AttachAction|AssociateAction>  $header
             * @param  list<BuiltinAction>  $rows
             */
            public function __construct(private readonly Relation $relation, private readonly array $header, private readonly array $rows) {}

            public function relationship(Columns $owner): Relation
            {
                return $this->relation;
            }

            public function form(Columns $columns): Form
            {
                return Form::make([]);
            }

            public function table(Columns $columns): Table
            {
                return Table::make([TextColumn::make((new Columns(Post::class))->title)])->recordActions($this->rows)->toolbarActions([]);
            }

            public function headerActions(Columns $columns): array
            {
                return $this->header;
            }
        };
        /** @var \Halogen\Resource<Model> $posts */
        $posts = self::rows();

        return new ManagedResource($posts, new RegisteredManager($manager, User::class), new User, $posts, 'update');
    }

    /** @param Columns<Post> $post */
    private static function stages(Columns $post): SelectFilter
    {
        return SelectFilter::make($post->status)->options(['draft' => 'Draft', 'published' => 'Published'])->multiple();
    }

    /**
     * @param  Closure(Table, Columns<Post>): Table  $laidOut
     * @return resource<Post>
     */
    private static function titled(Closure $laidOut): Resource
    {
        return self::list(fn (Columns $post): Table => $laidOut(Table::make([TextColumn::make($post->title)])->recordActions([])->toolbarActions([]), $post));
    }

    /**
     * @param  Closure(Columns<Post>): list<Column>  $columns
     * @return resource<Post>
     */
    private static function footed(Closure $columns, bool $isGrouped = false): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make($columns($post))->recordActions([])->toolbarActions([])->groups($isGrouped ? [Group::make($post->status)] : []));
    }

    /**
     * @param  Closure(Table): Table  $laidOut
     * @return resource<Post>
     */
    private static function toggled(Closure $laidOut): Resource
    {
        return self::list(fn (Columns $post): Table => $laidOut(Table::make([TextColumn::make($post->title), TextColumn::make($post->status)->toggleable()])->recordActions([])->toolbarActions([])));
    }

    /**
     * @param  Closure(Group): Group  $grouped
     * @return resource<Post>
     */
    private static function grouped(Closure $grouped): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title)->sortable(), TextColumn::make($post->status)->sortable()])
            ->recordActions([])->toolbarActions([])->groups([$grouped(Group::make($post->status))]));
    }

    /** @return resource<Post> */
    private static function cards(): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make([
            Split::make([
                Stack::make([TextColumn::make($post->title)->sortable()->cardTitle(), TextColumn::make($post->status)->cardMeta()]),
                TextColumn::make($post->reading_time)->suffix(' min')->grow()->cardMeta(),
            ])->from(ContainerSize::Sm),
            Panel::make([TextColumn::make($post->excerpt)])->collapsed(),
        ])->contentGrid(['default' => 1, 'md' => 2])->recordActions([])->toolbarActions([]));
    }

    /** @return resource<Post> */
    private static function chrome(RecordActionsPosition $position): Resource
    {
        return self::list(fn (Columns $post): Table => Table::make([TextColumn::make($post->title), TextColumn::make($post->status)])
            ->recordActions([EditAction::make()])
            ->recordActionsPosition($position));
    }

    /**
     * @param  Closure(Columns<Post>): Table  $table
     * @return resource<Post>
     */
    private static function list(Closure $table): Resource
    {
        return new /** @extends \Halogen\Resource<Post> */ class($table) extends Resource
        {
            protected string $model = Post::class;

            public function hasStickyFormActions(): bool
            {
                return false;
            }

            /** @param Closure(Columns<Post>): Table $build */
            public function __construct(private readonly Closure $build) {}

            public function form(Columns $post): Form
            {
                return Form::make([]);
            }

            public function table(Columns $post): Table
            {
                return ($this->build)($post);
            }
        };
    }
}
