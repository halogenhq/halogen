<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;

/**
 * The fields that the form of a redirect and the modal of a missing page share.
 *
 * @internal
 */
final class RedirectFields
{
    /** @param Column<Model|Input, string> $address */
    public static function leadsTo(Column $address): TextInput
    {
        return TextInput::make($address)->label(__('Leads to'))->placeholder('/the-page-that-answers-it')->required()->maxLength(2048);
    }

    /** @param Column<Model|Input, RedirectStatus> $status */
    public static function status(Column $status): Select
    {
        return Select::enum($status)->label(__('Type'))->required()->default(RedirectStatus::Permanent)->helperText(__('Temporary if the old address comes back.'));
    }
}
