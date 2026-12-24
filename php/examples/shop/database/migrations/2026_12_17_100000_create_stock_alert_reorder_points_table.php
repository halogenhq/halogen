<?php

declare(strict_types=1);

// #region extending/build-a-plugin/reorder-points-table
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('stock_alert_reorder_points', function (Blueprint $table) {
            $table->foreignId('product_id')->primary()->constrained()->cascadeOnDelete();
            $table->integer('reorder_below');
        });
    }
};
// #endregion extending/build-a-plugin/reorder-points-table
