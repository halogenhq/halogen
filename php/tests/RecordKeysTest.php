<?php

declare(strict_types=1);

use Halogen\Eloquent\Conditions;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

uses(WorkshopTestCase::class);

it('asks a column of UUIDs for no other text, whatever the model says of its key', function () {
    Schema::create('parcels', function (Blueprint $table) {
        $table->uuid('id')->primary();
        $table->string('code');
    });
    $parcel = new class extends Model
    {
        protected $table = 'parcels';

        protected $keyType = 'string';

        public $incrementing = false;
    };
    $takes = fn (string $column, string $key): bool => Conditions::takesKey($parcel, $column, $key);

    expect($takes('id', 'nowhere'))->toBe(DB::getDriverName() !== 'pgsql')
        ->and($takes('id', '0198c0de-0000-7000-8000-000000000001'))->toBeTrue()
        ->and($takes('code', 'nowhere'))->toBeTrue();
    Schema::drop('parcels');
});
