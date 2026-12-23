<?php

declare(strict_types=1);

namespace Docs\RelatedValues;

// #region extending/custom-components/related-uploads
use App\Models\Product;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;

/**
 * The safety certificates that the team adds to a product.
 *
 * @extends RelatedValue<Product, list<string>>
 */
final class Certificates extends RelatedValue
{
    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        return [];
    }

    public function check(?Model $record, mixed $value, Check $check): void
    {
        foreach ($value as $place => $token) {
            if ($check->upload($token) === null) {
                throw ValidationException::withMessages(["{$check->field}.{$place}" => 'Upload this file again.']);
            }
        }
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $disk = Storage::disk('local');
        $names = [];
        foreach ($value as $token) {
            $upload = $save->upload($token);
            $path = (string) $disk->putFile("certificates/{$record->id}", $upload->file());
            $save->onRollback(fn () => $disk->delete($path));
            $names[] = $upload->name;
        }

        return $names === [] ? null : new Change(null, $names);
    }
}
// #endregion extending/custom-components/related-uploads
