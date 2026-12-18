"use client";

/** @jsxRuntime automatic */
import React from "./react-types";

const view: React.ReactNode = <><div /></>;
expect(view).toMatchObject({ props: { children: { type: "div" } } });
