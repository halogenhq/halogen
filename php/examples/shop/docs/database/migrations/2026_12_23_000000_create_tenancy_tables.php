<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

// The tables of the tenancy page, whose shop has several stores.
return new class extends Migration
{
    public function up(): void
    {
        Schema::create('stores', function (Blueprint $table): void {
            $table->id();
            $table->string('name');
            $table->string('slug')->unique();
            $table->string('logo')->nullable();
            $table->timestamps();
        });
        Schema::create('subscriptions', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('store_id')->constrained();
            $table->timestamp('ends_at');
            $table->timestamps();
        });
        Schema::create('store_user', function (Blueprint $table): void {
            $table->foreignId('store_id')->constrained();
            $table->foreignId('user_id')->constrained();
        });
        Schema::create('coupons', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('store_id')->constrained();
            $table->string('code', 32);
            $table->integer('percent_off');
            $table->timestamps();
            $table->unique(['store_id', 'code']);
        });
        Schema::create('redemptions', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('coupon_id')->constrained();
            $table->string('customer_email');
            $table->timestamps();
        });
        Schema::create('suppliers', function (Blueprint $table): void {
            $table->id();
            $table->string('name');
            $table->string('email');
            $table->timestamps();
        });
        Schema::create('store_supplier', function (Blueprint $table): void {
            $table->foreignId('store_id')->constrained();
            $table->foreignId('supplier_id')->constrained();
        });
    }
};
