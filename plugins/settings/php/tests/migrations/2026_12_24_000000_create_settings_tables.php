<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        (require dirname(__DIR__, 4).'/vendor/spatie/laravel-settings/database/migrations/create_settings_table.php.stub')->up();
        Schema::create('stores', function (Blueprint $table): void {
            $table->id();
            $table->string('name');
        });
    }
};
