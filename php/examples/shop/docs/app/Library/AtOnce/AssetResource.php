<?php

declare(strict_types=1);

namespace Docs\Library\AtOnce;

use App\Models\Asset;
use Docs\Library\AssetResource as Library;
use Docs\Library\UploadPictures;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;

/** @extends \Halogen\Resource<Asset> */
final class AssetResource extends Resource
{
    public function recordTitle(Columns $asset): Column
    {
        return $asset->title;
    }

    public function form(Columns $asset): Form
    {
        return (new Library)->form($asset);
    }

    public function table(Columns $asset): Table
    {
        return (new Library)->table($asset);
    }

    // #region resources/file-library/upload-pictures-header
    public function indexHeaderActions(): array
    {
        return [UploadPictures::class];
    }
    // #endregion resources/file-library/upload-pictures-header
}
