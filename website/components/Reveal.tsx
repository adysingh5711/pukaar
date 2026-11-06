"use client";

import { useEffect, useRef } from "react";

type Props = { children: React.ReactNode; className?: string; i?: number; as?: "div" | "li" };

// Fades its children up once they scroll into view. CSS does the motion.
export function Reveal({ children, className = "", i = 0, as: Tag = "div" }: Props) {
  const ref = useRef<HTMLDivElement & HTMLLIElement>(null);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const io = new IntersectionObserver(
      ([e]) => {
        if (e.isIntersecting) {
          el.setAttribute("data-shown", "");
          io.disconnect();
        }
      },
      { rootMargin: "0px 0px -10% 0px" },
    );
    io.observe(el);
    return () => io.disconnect();
  }, []);
  return (
    <Tag ref={ref} className={`reveal ${className}`} style={{ "--i": i } as React.CSSProperties}>
      {children}
    </Tag>
  );
}
