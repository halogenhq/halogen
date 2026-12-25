<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\Form\CustomLayout;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\CustomColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
final class SketchResource extends Resource
{
    protected string $model = Post::class;

    public function slug(): string
    {
        return 'sketches';
    }

    public function hasNavigation(): bool
    {
        return false;
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            CustomLayout::make('Postcard')->props(['stamp' => 'Hà Nội'])->columnSpanFull()->schema([
                TextInput::make($post->title)->required(),
                CustomField::make($post->settings, 'MapPicker')->props(['zoom' => 12])->dehydrateStateUsing(fn (mixed $value): mixed => is_array($value) ? [...$value, 'seen' => true] : $value),
            ]),
            CustomField::make($post->status, 'StatusWheel')->default('draft'),
            CustomField::make($post->featured, 'Lamp')->visibleFor('feature'),
            CustomField::make($post->fee, 'Dial')->rules(['max:100']),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title),
            CustomColumn::make($post->settings, 'MapThumb')->props(['zoom' => 4])->description($post->title)->tooltip('Where it takes place'),
            CustomColumn::relationship($post->author->name, 'Face')->sortable(),
            CustomColumn::computed('length', 'Bar', fn (Post $post): int => mb_strlen((string) $post->title))->sortableBy($post->title)->searchableBy($post->title),
        ]);
    }
}
