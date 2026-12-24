<?php

// #region getting-started/tutorial-ship/3
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('orders', function (Blueprint $table) {
            $table->index('customer_id');
            $table->index('total');
        });
        Schema::table('order_items', function (Blueprint $table) {
            $table->index('order_id');
            $table->index('product_id');
        });
        Schema::table('products', function (Blueprint $table) {
            $table->index('category_id');
            $table->index('price');
            $table->index('stock');
            $table->index('status');
        });
        Schema::table('customers', function (Blueprint $table) {
            $table->index('country');
        });
        Schema::table('categories', function (Blueprint $table) {
            $table->index('parent_id');
            $table->index('name');
        });
    }
};
// #endregion getting-started/tutorial-ship/3
