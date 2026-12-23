<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Derive;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Table\IconColumn;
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

        return [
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
        ];
    }

    /** @return array<string, list<resource<Post>>> */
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
