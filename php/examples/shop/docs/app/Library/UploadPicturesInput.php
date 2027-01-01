<?php

declare(strict_types=1);

namespace Docs\Library;

// #region resources/file-library/upload-pictures
use Halogen\Action\Input;

final readonly class UploadPicturesInput implements Input
{
    /**
     * @param  list<string>  $pictures
     * @param  array<string, string>  $names  The name that each file had on the user's computer, by its path.
     */
    public function __construct(public array $pictures, public array $names = []) {}
}
// #endregion resources/file-library/upload-pictures
