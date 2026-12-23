<?php

declare(strict_types=1);

// #region tables/search/11
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        if (DB::getDriverName() === 'sqlite') {
            return;
        }

        Schema::table('products', function (Blueprint $table): void {
            $table->fullText(['name', 'sku'])->language('english');
        });
    }
};
// #endregion tables/search/11
