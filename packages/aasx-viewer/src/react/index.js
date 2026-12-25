"use client";
import * as React from "react";
import "../index.js";

// useLayoutEffect prints a warning during server rendering.
const useIsomorphicLayoutEffect = typeof window !== "undefined" ? React.useLayoutEffect : React.useEffect;
// React 19 maps className for custom elements. Older versions need the class attribute.
const CLASS_PROP = parseInt(React.version || "18", 10) >= 19 ? "className" : "class";

export const AasxViewer = React.forwardRef(function (props, forwardedRef) {
  const {
    model = null,
    viewModel = null,
    sections,
    src,
    theme,
    onNodeSelect,
    onSelect,
    className,
    style,
    children,
    ...rest
  } = props;
  const element = React.useRef(null);
  const handler = React.useRef(onNodeSelect || onSelect);

  useIsomorphicLayoutEffect(() => {
    handler.current = onNodeSelect || onSelect;
  });
  useIsomorphicLayoutEffect(() => {
    if (element.current) element.current.model = model || viewModel;
  }, [model, viewModel]);
  React.useEffect(() => {
    const node = element.current;
    if (!node) return;
    const listener = (event) => {
      if (handler.current) handler.current(event.detail, event);
    };
    node.addEventListener("aasx-select", listener);
    return () => {
      node.removeEventListener("aasx-select", listener);
    };
  }, []);

  const ref = React.useCallback(
    (node) => {
      element.current = node;
      if (typeof forwardedRef == "function") forwardedRef(node);
      else if (forwardedRef && typeof forwardedRef == "object") forwardedRef.current = node;
    },
    [forwardedRef],
  );
  return React.createElement(
    "aasx-viewer",
    { ref, sections, src, theme, style, [CLASS_PROP]: className, ...rest },
    children,
  );
});
export default AasxViewer;
