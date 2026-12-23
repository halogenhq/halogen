<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Carbon\WeekDay;
use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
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
use Halogen\Form\MorphToSelect;
use Halogen\Form\MorphType;
use Halogen\Form\OneTimeCodeInput;
use Halogen\Form\PhoneInput;
use Halogen\Form\Radio;
use Halogen\Form\Select;
use Halogen\Form\Slider;
use Halogen\Form\Slot;
use Halogen\Form\TagsInput;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\ActionSize;
use Halogen\Schema\Autocapitalize;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\Color;
use Halogen\Schema\ColorFormat;
use Halogen\Schema\Derive;
use Halogen\Schema\GridDirection;
use Halogen\Schema\Icon;
use Halogen\Schema\Language;
use Halogen\Schema\Operation;
use Halogen\Schema\PanelLayout;
use Halogen\Schema\PhoneFormat;
use Halogen\Schema\SelectPosition;
use Halogen\Schema\SplitKey;
use Halogen\Table\IconColumn;
use Halogen\Table\ImageColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Support\Facades\Date;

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
                        ->label('Opens')->placeholder('Search the archive')->required(),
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
            ],
            'key-value' => [
                Form::make([
                    KeyValue::make($post->sources)->keyLabel('Outlet')->valueLabel('Link')->keyPlaceholder('The Forge')->valuePlaceholder('https://'),
                ]),
                Form::make([
                    KeyValue::make($post->links)->keyLabel('Outlet')->valueLabel('Link')->reorderableWithButtons(),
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
            ],
            'text-details' => [
                Form::make([
                    TextInput::make($post->fee)->nullable()->moneyMask()->prefix('$'),
                    TextInput::make($post->slug)->mask('99-aaaa'),
                    TextInput::make($post->category)->nullable()->datalist('Rust', 'Laravel')->autocapitalize(Autocapitalize::Words),
                    TextInput::make($post->title)->copyable(),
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
            'date-range-picker' => [
                Form::make([
                    DateRangePicker::make($post->starts_at, $post->ends_at)->label('When')->helperText('Venues book their rooms by the quarter hour.')
                        ->required()->timezone('Asia/Ho_Chi_Minh')->minutesStep(15),
                ]),
            ],
        ];
    }

    /**
     * The forms that PHP builds of a file whose other cases wait for their phases, by the case's place.
     *
     * @return array<string, array<int, Form>>
     */
    public static function partialForms(): array
    {
        $post = new Columns(Post::class);

        return [
            'field-presentation' => [
                1 => Form::make([
                    TextInput::make($post->slug)->required()->withoutRequiredMark()->afterLabel(Slot::text('Public')->icon(Icon::Globe)->color(Color::Info)),
                    TextInput::make($post->excerpt)->nullable()->maxLength(160)->belowContent(Slot::characterCount()),
                ]),
            ],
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

    /** @return array<string, array<int, resource<Post>>> */
    public static function resources(): array
    {
        return [
            'icon-column' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    IconColumn::boolean($post->published)->sortable(),
                    IconColumn::boolean($post->featured)->trueIcon(Icon::Star)->falseColor(Color::Gray),
                    IconColumn::make($post->status)->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])->colors(['published' => Color::Success]),
                ])),
            ],
            'icon-column-labels' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    IconColumn::boolean($post->published)->labels([true => 'Live', false => 'Not live']),
                    IconColumn::make($post->status)
                        ->icons(['draft' => Icon::Pencil, 'published' => Icon::Check])
                        ->labels(['draft' => 'Draft', 'published' => 'Published'])
                        ->iconOnly(),
                ])),
            ],
            'image-column' => [
                self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    ImageColumn::make($post->cover)->alt('Cover')->circular()->imageHeight(40),
                    ImageColumn::make($post->gallery)->decorative()->stacked()->limit(2),
                ])),
            ],
            'openable-images' => [
                1 => self::list(fn (Columns $post): Table => Table::make([
                    TextColumn::make($post->title),
                    ImageColumn::make($post->cover)->alt("The post's cover")->openable(),
                ])),
            ],
        ];
    }

    /** @return array<string, array<int, Infolist>> */
    public static function infolists(): array
    {
        $post = new Columns(Post::class);

        return [
            'file-entry' => [Infolist::make([
                FileEntry::make($post->gallery)->label('Slides'),
                FileEntry::make($post->cover)->label('Poster')->placeholder('No poster'),
            ])],
            'image-entry' => [Infolist::make([
                ImageEntry::make($post->cover)->alt("The post's cover")->size(160),
                ImageEntry::make($post->gallery)->decorative()->circular()->stacked()->limit(2),
            ])],
            'openable-images' => [Infolist::make([
                ImageEntry::make($post->gallery)->label('Photos')->alt('The meetup')->openable(),
            ])],
        ];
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

            public function recordTitle(Columns $post): Column
            {
                return $post->title;
            }
        };
    }
}
