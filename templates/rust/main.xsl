<xsl:stylesheet version="3.0"
  xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
  xmlns:xs="http://www.w3.org/2001/XMLSchema"
  xmlns:map="http://www.w3.org/2005/xpath-functions/map"
  xmlns:array="http://www.w3.org/2005/xpath-functions/array"
  xmlns:kmd="http://kurento.org/kmd"
  expand-text="yes">

<xsl:output method="text" encoding="UTF-8"/>

<!-- Include common utilities (kmd:snake, kmd:cap, etc.) -->
<xsl:include href="../common/functions.xsl"/>

<!-- Include Rust-specific modules -->
<xsl:include href="functions.xsl"/>
<xsl:include href="complex_type.xsl"/>
<xsl:include href="event.xsl"/>
<xsl:include href="remote_class.xsl"/>

<!-- ============================================================
     Entry point
     ============================================================ -->
<xsl:template match="/">
  <xsl:variable name="kmd" select="parse-json(/*/@kmd)"/>
  <xsl:variable name="module_name" select="$kmd?name"/>
  <xsl:variable name="module_version" select="$kmd?version"/>

  <xsl:variable name="complex_types" select="$kmd?complexTypes"/>
  <xsl:variable name="events" select="$kmd?events"/>
  <xsl:variable name="remote_classes" select="$kmd?remoteClasses"/>

  <!-- 현재 모듈 + 의존 모듈의 모든 remoteClass 이름 -->
  <xsl:variable name="remote_names" as="xs:string*">
    <xsl:choose>
      <xsl:when test="map:contains($kmd, '_all_remote_names')">
        <xsl:variable name="arr" select="$kmd?_all_remote_names"/>
        <xsl:for-each select="1 to array:size($arr)">
          <xsl:value-of select="array:get($arr, .)"/>
        </xsl:for-each>
      </xsl:when>
      <xsl:otherwise>
        <xsl:for-each select="1 to array:size($remote_classes)">
          <xsl:value-of select="array:get($remote_classes, .)?name"/>
        </xsl:for-each>
      </xsl:otherwise>
    </xsl:choose>
  </xsl:variable>

  <!-- ========== complexTypes ========== -->
  <xsl:for-each select="1 to array:size($complex_types)">
    <xsl:variable name="ct" select="array:get($complex_types, .)"/>
    <xsl:call-template name="rs-complex-type">
      <xsl:with-param name="ct" select="$ct"/>
      <xsl:with-param name="module_name" select="$module_name"/>
      <xsl:with-param name="remote_names" select="$remote_names"/>
    </xsl:call-template>
  </xsl:for-each>

  <!-- ========== events ========== -->
  <xsl:for-each select="1 to array:size($events)">
    <xsl:variable name="evt" select="array:get($events, .)"/>
    <xsl:call-template name="rs-event">
      <xsl:with-param name="evt" select="$evt"/>
      <xsl:with-param name="module_name" select="$module_name"/>
      <xsl:with-param name="remote_names" select="$remote_names"/>
    </xsl:call-template>
  </xsl:for-each>

  <!-- ========== remoteClasses ========== -->
  <xsl:for-each select="1 to array:size($remote_classes)">
    <xsl:variable name="rc" select="array:get($remote_classes, .)"/>
    <xsl:call-template name="rs-remote-class">
      <xsl:with-param name="rc" select="$rc"/>
      <xsl:with-param name="module_name" select="$module_name"/>
      <xsl:with-param name="remote_names" select="$remote_names"/>
    </xsl:call-template>
  </xsl:for-each>

  <!-- ========== mod.rs ========== -->
  <xsl:text>###FILE:mod.rs###&#xA;</xsl:text>
  <xsl:text>// AUTO-GENERATED from {$module_name}.kmd.json — do not edit manually&#xA;</xsl:text>

  <!-- cross-module imports -->
  <xsl:if test="map:contains($kmd, 'imports')">
    <xsl:variable name="imports" select="$kmd?imports"/>
    <xsl:for-each select="1 to array:size($imports)">
      <xsl:variable name="imp" select="array:get($imports, .)"/>
      <xsl:text>#[allow(unused_imports)]&#xA;</xsl:text>
      <xsl:text>use crate::{$imp?name}::*;&#xA;</xsl:text>
    </xsl:for-each>
  </xsl:if>
  <xsl:text>&#xA;</xsl:text>

  <xsl:text>// Complex types&#xA;</xsl:text>
  <xsl:for-each select="1 to array:size($complex_types)">
    <xsl:variable name="ct" select="array:get($complex_types, .)"/>
    <xsl:text>mod {kmd:snake(string($ct?name))};&#xA;</xsl:text>
    <xsl:text>#[allow(unused_imports)]&#xA;</xsl:text>
    <xsl:text>pub use {kmd:snake(string($ct?name))}::{$ct?name};&#xA;</xsl:text>
  </xsl:for-each>

  <xsl:text>&#xA;// Events&#xA;</xsl:text>
  <xsl:for-each select="1 to array:size($events)">
    <xsl:variable name="evt" select="array:get($events, .)"/>
    <xsl:text>mod {kmd:snake(string($evt?name))}_event;&#xA;</xsl:text>
    <xsl:text>#[allow(unused_imports)]&#xA;</xsl:text>
    <xsl:text>pub use {kmd:snake(string($evt?name))}_event::{$evt?name}Event;&#xA;</xsl:text>
  </xsl:for-each>

  <xsl:text>&#xA;// Remote classes&#xA;</xsl:text>
  <xsl:for-each select="1 to array:size($remote_classes)">
    <xsl:variable name="rc" select="array:get($remote_classes, .)"/>
    <xsl:text>mod {kmd:snake(string($rc?name))};&#xA;</xsl:text>
    <xsl:text>#[allow(unused_imports)]&#xA;</xsl:text>
    <xsl:text>pub use {kmd:snake(string($rc?name))}::{$rc?name};&#xA;</xsl:text>
  </xsl:for-each>

  <xsl:text>&#xA;###FILE_BOUNDARY###&#xA;</xsl:text>
</xsl:template>

</xsl:stylesheet>
