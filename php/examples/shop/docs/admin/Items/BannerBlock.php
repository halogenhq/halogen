<?php

declare(strict_types=1);

namespace App\Admin\Items;

// #region forms/repeater/builder-2
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\TextInput;

final readonly class BannerBlock implements Input
{
    public function __construct(
        public string $heading,
        public ?string $subheading = null,
        public ?string $image = null,
    ) {}

    /**
     * @param  Columns<self>  $banner
     * @return list<Field>
     */
    public static function fields(Columns $banner): array
    {
        return [
            TextInput::make($banner->heading)->required(),
            TextInput::make($banner->subheading)->nullable(),
            FileUpload::make($banner->image)->image()->disk('public'),
        ];
    }
}
// #endregion forms/repeater/builder-2
