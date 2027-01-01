<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\Form\Toggle;
use Halogen\RelatedValues\FileRules;
use Halogen\RelatedValues\Upload;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;

/**
 * Files the print that its modal uploads, unless the archive is sealed.
 *
 * @extends Action<Article, Prints>
 */
final class FilePrint extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(Prints::class, fn (Columns $input): array => [
            CustomField::make($input->print, 'PhotoUpload')->uploads(FileRules::make()->image()->maxSize(1))->required(),
            Toggle::make($input->sealed),
        ]);
    }

    public function handle(Article $article, Prints $input): null
    {
        $print = Upload::take($input->print);
        Storage::disk('public')->putFileAs('prints', $print->file(), $print->name);
        if ($input->sealed) {
            throw ValidationException::withMessages(['sealed' => 'Open the archive first.']);
        }

        return null;
    }
}
