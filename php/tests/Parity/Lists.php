<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Action\ClientAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;
use Halogen\Form\DateTimePicker;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\KeyValue;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TableColumn;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Schema\Alignment;
use Halogen\Schema\Icon;
use Halogen\Tests\Parity\Items\Credit;
use Halogen\Tests\Parity\Items\Figure;
use Halogen\Tests\Parity\Items\Quote;
use Illuminate\Support\Facades\Date;

/** The forms of the corpus's repeaters and builders. */
final class Lists
{
    /** @return array<string, list<Form>> */
    public static function forms(): array
    {
        $post = new Columns(Post::class);
        $quote = BuilderBlock::make('quote', Quote::class, fn (Columns $quote): array => [TextInput::make($quote->text)]);
        $figure = BuilderBlock::make('figure', Figure::class, fn (Columns $figure): array => [TextInput::make($figure->caption)])->label('Figure caption');

        return [
            'repeated-setters' => [
                Form::make([
                    TextInput::make($post->category)->nullable()->maxLength(10)->maxLength(20)->datalist('Rust')->datalist('Laravel'),
                    DateTimePicker::make($post->embargo_on)->minDate(Date::create(2024))->minDate(Date::create(2025))
                        ->maxDate(Date::create(2028))->maxDate(Date::create(2027, 6, 30)),
                    TagsInput::make($post->tags)->default('ops')->default('rust')->suggestions('rust')->suggestions('ops'),
                ]),
            ],
            'list-items' => [
                Form::make([
                    Builder::make($post->blocks)->blocks([
                        BuilderBlock::make('quote', Quote::class, fn (Columns $quote): array => [TextInput::make($quote->text)])
                            ->icon(Icon::Quote)->group('Text')->maxItems(1),
                        BuilderBlock::make('figure', Figure::class, fn (Columns $figure): array => [TextInput::make($figure->caption)])
                            ->label('Figure caption')->icon(Icon::Image)->group('Media'),
                    ])->addActionLabel('Add a block')->blockIcons()->searchable(),
                ]),
                Form::make([Builder::make($post->blocks)->blocks([$figure])->blockPreviews()]),
                Form::make([
                    Repeater::make($post->credits, Credit::class, fn (Columns $credit): array => [
                        TextInput::make($credit->name),
                        self::role($credit)->distinctSiblingOptions(),
                    ]),
                ]),
            ],
            'list-modes' => [
                Form::make([
                    self::credits($post)->compact()->table([
                        TableColumn::make('Name')->markAsRequired(),
                        TableColumn::make('Role')->alignment(Alignment::Start)->width('12rem'),
                    ]),
                ]),
                Form::make([
                    Repeater::make($post->credits, Credit::class, fn (Columns $credit): array => [TextInput::make($credit->name), TextInput::make($credit->role)])
                        ->itemLabel(fn (Columns $credit) => $credit->name)->itemNumbers()->requiresDeleteConfirmation()->grid(2)
                        ->extraItemActions(fn (Columns $credit): array => [ClientAction::copy('Copy name', $credit->name)]),
                ]),
                Form::make([self::names($post)->itemLabel(fn (Columns $credit) => $credit->name)->addBetween()->simple()]),
                Form::make([self::names($post)->minItems(1)->defaultItems(2)]),
                Form::make([Builder::make($post->blocks)->blocks([$quote])->addBetween()->requiresDeleteConfirmation()]),
                Form::make([
                    FileUpload::make($post->gallery)->reorderable(),
                    TagsInput::make($post->tags)->reorderable(),
                ]),
                Form::make([
                    self::names($post)->itemLabel(fn (Columns $credit) => $credit->name)->withoutReorderingButtons(),
                    Builder::make($post->blocks)->blocks([$quote])->withoutReorderingButtons(),
                    KeyValue::make($post->links)->reorderable()->withoutReorderingButtons(),
                    FileUpload::make($post->gallery)->reorderable()->withoutReorderingButtons(),
                    TagsInput::make($post->tags)->reorderable()->withoutReorderingButtons(),
                ]),
            ],
            'repeater' => [
                Form::make([self::credits($post)->columns(2)->minItems(1)->maxItems(5)->addActionLabel('Add a credit')->cloneable()->collapsible()]),
                Form::make([
                    self::names($post)->itemLabel(fn (Columns $credit) => $credit->name)->withoutAdding()->withoutDeleting()->withoutReordering()->collapsed(),
                ]),
            ],
            'builder' => [
                Form::make([
                    Builder::make($post->blocks)->blocks([
                        BuilderBlock::make('quote', Quote::class, fn (Columns $quote): array => [
                            TextInput::make($quote->text)->required(),
                            TextInput::make($quote->source)->nullable(),
                        ]),
                        $figure,
                    ])->maxItems(10)->addActionLabel('Add a block')->collapsible(),
                ]),
                Form::make([Builder::make($post->blocks)->blocks([$figure])->withoutAdding()->withoutDeleting()->withoutReordering()]),
            ],
            'zero-limits' => [
                Form::make([
                    TagsInput::make($post->tags)->maxItems(0),
                    Repeater::make($post->credits, Credit::class, fn (Columns $credit): array => [TextInput::make($credit->name)->required()])->maxItems(0),
                ]),
            ],
        ];
    }

    /**
     * @param  Columns<Post>  $post
     * @return Repeater<Credit>
     */
    private static function credits(Columns $post): Repeater
    {
        return Repeater::make($post->credits, Credit::class, fn (Columns $credit): array => [TextInput::make($credit->name)->required(), self::role($credit)])
            ->itemLabel(fn (Columns $credit) => $credit->name);
    }

    /**
     * @param  Columns<Post>  $post
     * @return Repeater<Credit>
     */
    private static function names(Columns $post): Repeater
    {
        return Repeater::make($post->credits, Credit::class, fn (Columns $credit): array => [TextInput::make($credit->name)]);
    }

    /** @param Columns<Credit> $credit */
    private static function role(Columns $credit): Select
    {
        return Select::make($credit->role)->options(['photo' => 'Photography', 'edit' => 'Editing'])->required();
    }
}
