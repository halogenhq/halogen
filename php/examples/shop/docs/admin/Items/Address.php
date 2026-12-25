<?php

declare(strict_types=1);

namespace App\Admin\Items;

// #region forms/repeater/2
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;

/** An address that a customer ships to, one of the list on their record. */
final readonly class Address implements Input
{
    public function __construct(
        public string $label,
        public string $street,
        public string $city,
        public string $country,
        public ?string $postal_code = null,
        public bool $primary = false,
    ) {}

    /**
     * @param  Columns<self>  $address
     * @return list<TextInput>
     */
    public static function fields(Columns $address): array
    {
        return [
            TextInput::make($address->label)->required(),
            TextInput::make($address->street)->required(),
            TextInput::make($address->city)->required(),
            TextInput::make($address->country)->required(),
        ];
    }
}
// #endregion forms/repeater/2
