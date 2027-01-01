<?php

declare(strict_types=1);

namespace Docs\Library;

// #region resources/file-library/upload-pictures
use App\Models\Asset;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Hidden;

/** @extends ResourceAction<Asset, UploadPicturesInput> */
final class UploadPictures extends ResourceAction
{
    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(UploadPicturesInput::class, fn (Columns $input): array => [
            FileUpload::make($input->pictures)
                ->image()
                ->disk('public')
                ->directory('library')
                ->required()
                ->maxFiles(20)
                ->storeFileNamesIn($input->names),
            Hidden::make($input->names),
        ]);
    }

    public function handle(UploadPicturesInput $input): ActionResult
    {
        foreach ($input->pictures as $file) {
            $asset = new Asset;
            $asset->title = pathinfo($input->names[$file], PATHINFO_FILENAME);
            $asset->file = $file;
            $asset->save();
        }

        return ActionResult::success('Added '.count($input->pictures).' pictures.');
    }
}
// #endregion resources/file-library/upload-pictures
