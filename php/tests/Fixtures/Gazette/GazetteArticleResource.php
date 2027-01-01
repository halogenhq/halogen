<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\CustomEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\CheckboxList;
use Halogen\Form\CustomField;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\RelatedValues\FileRules;
use Halogen\Resource;
use Halogen\Table\CustomColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Article;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Article> */
class GazetteArticleResource extends Resource
{
    protected string $model = Article::class;

    public function tenantOwnershipRelationship(Columns $article): Relation
    {
        return $article->issue;
    }

    public function recordTitle(Columns $article): Column
    {
        return $article->title;
    }

    public function form(Columns $article): Form
    {
        return Form::make([
            TextInput::make($article->title)->required()->maxLength(120),
            Select::relationship($article->issue->title)->required(),
            Select::relationship($article->author->name)->required(),
            CustomField::related($article->input('stickers'), new Stickers, 'StickerPicker')->rules(['max:3']),
            CheckboxList::related($article->input('slots'), new Slots),
            CustomField::related($article->input('quota'), new Quota, 'QuotaInput')->rules(['min:1'])->visibleFor('annotate')->disabledWhen(field($article->title)->eq('Sealed')),
            CustomField::related($article->input('photos'), new Photos, 'PhotoUpload')->uploads(FileRules::make()->image()->maxSize(1)),
            TagsInput::related($article->input('keywords'), new Keywords)->suggestions('Harbour')->newTagsFor('annotate')->emptyMessage('No keyword matches.')->searchDebounce(500),
        ]);
    }

    public function infolist(Columns $article): Infolist
    {
        return Infolist::make([
            TextEntry::make($article->title),
            TextEntry::loaded('quota', (new Quota)->load(...))->visibleFor('annotate')->suffix(' lines'),
            CustomEntry::loaded('stickers', 'StickerList', (new Stickers)->load(...)),
        ]);
    }

    public function table(Columns $article): Table
    {
        return Table::make([TextColumn::make($article->title), TextColumn::loaded('quota', (new Quota)->load(...))->visibleFor('annotate'), CustomColumn::loaded('stickers', 'StickerList', (new Stickers)->load(...))])
            ->recordActions([EditAction::make(), FilePrint::class, ReplicateAction::make()->excludedAttributes([$article->input('slots')])]);
    }

    public function import(Columns $article): Importer
    {
        return Importer::make([
            ImportColumn::make($article->title)->requiredMapping(),
            ImportColumn::relationship($article->issue->title),
            ImportColumn::relationship($article->author->name),
            ImportColumn::make($article->input('stickers')),
        ])->resolveRecord($article->title);
    }

    public function api(Columns $article): ApiAccess
    {
        return ApiAccess::read()->create()->update()->action(FilePrint::class);
    }

    public function ai(Columns $article): AiAccess
    {
        return AiAccess::read()->create()->update()->action(FilePrint::class);
    }
}
