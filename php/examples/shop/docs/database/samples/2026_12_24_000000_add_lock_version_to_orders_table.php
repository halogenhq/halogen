<?php

declare(strict_types=1);

// #region resources/lifecycle-hooks/stale-saves-1
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('orders', function (Blueprint $table): void {
            $table->bigInteger('lock_version')->default(0);
        });
    }

    public function down(): void
    {
        Schema::dropColumns('orders', 'lock_version');
    }
};
// #endregion resources/lifecycle-hooks/stale-saves-1
